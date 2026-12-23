//! Invite a parent device (`parent-invites-parent`): what the baby unit does when a trusted
//! manager asks for an invite. The decisions live here once; the platform builds the fresh PSK
//! and the invite text when the hub asks for them (`HubEvent::InviteNeeded`), shows nothing on
//! its own and persists the new pairing only when the hub emits its pin after "Add".
//!
//! The pending link is a distinct state, not a normal link with a flag: it lives outside
//! `links`, has a stable id the hub never reuses, receives no audio, no microphone path and no
//! status, takes no part in grace or the gate, and keeps the joiner's pin in memory only.

use serde::{Deserialize, Serialize};

use super::gate::LinkGate;
use super::grace::At;
use super::{BabyHub, HubAction, HubEvent, HubInput, LinkId, hub_nonce};
use crate::invite::MAX_INVITE_BYTES;
use crate::link::{JoinNote, Link, LinkAction, LinkConfig, LinkInput};
use crate::protocol::{DataMessage, InviteRefusal, InviteText, Role};

/// How long an invite is valid (the baby invite's 5 minutes).
pub const INVITE_WINDOW_MS: u64 = 5 * 60 * 1_000;
/// How long the inviter has to answer after a device proved the invite.
pub const INVITE_CONFIRM_MS: u64 = 2 * 60 * 1_000;
/// How long the platform has to answer `InviteNeeded`; after it the hub takes new requests again.
pub const INVITE_BUILD_MS: u64 = 10 * 1_000;
/// How long the baby unit's invite lives without an alive sign of its screen (design D3): the
/// composed invite screen sends one about every 5 s, and "Add" is accepted only while it is fresh.
pub const INVITE_ALIVE_MS: u64 = 15 * 1_000;
/// How often the platform sends the alive sign while the invite screen is in front: a third of
/// [`INVITE_ALIVE_MS`], so two lost signs still keep the invite.
pub const INVITE_ALIVE_EVERY_MS: u64 = INVITE_ALIVE_MS / 3;
/// How long a declined invite's pending link stays to tell a joiner that reconnects: a waiting
/// joiner redials about every 13 s and may be between two attempts when the inviter says no.
pub const INVITE_DECLINE_LINGER_MS: u64 = 20 * 1_000;

/// Who opened an invite: a connected manager parent, or the unlocked baby unit itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum Inviter {
    Parent(LinkId),
    BabyUnit,
}

/// Why the baby unit's own invite ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum LocalInviteEnd {
    Added,
    Declined,
    Expired,
    Unanswered,
    Burned,
    Busy,
    Full,
    Unnamed,
    Unsupported,
    Cancelled,
}

/// The one open invite: its pending link and who asked.
pub(super) struct Open {
    id: LinkId,
    by: Inviter,
    link: Link,
    since: At,
    /// The baby unit's last alive sign (the open time at first); unused for a parent's invite.
    alive_at: At,
    /// When a device proved the invite and waits for the inviter's answer.
    waiting_since: Option<At>,
    /// Declined: the link stays until then, only to tell the joiner, and counts as no invite.
    lingering_until: Option<At>,
}

impl Open {
    fn new(id: LinkId, by: Inviter, link: Link, now: At) -> Self {
        Self {
            id,
            by,
            link,
            since: now,
            alive_at: now,
            waiting_since: None,
            lingering_until: None,
        }
    }

    /// The baby unit's screen reported in the last [`INVITE_ALIVE_MS`].
    fn screen_alive(&self, now: At) -> bool {
        now.since(self.alive_at) < INVITE_ALIVE_MS
    }

    /// How the invite ran out, if it did: the confirm window of a device that proved the invite
    /// (the code's own 5 minutes may be over by then) or the invite's own window.
    fn ran_out(&self, now: At) -> Option<LocalInviteEnd> {
        match self.waiting_since {
            Some(t) => (now.since(t) >= INVITE_CONFIRM_MS).then_some(LocalInviteEnd::Unanswered),
            None => (now.since(self.since) >= INVITE_WINDOW_MS).then_some(LocalInviteEnd::Expired),
        }
    }
}

/// The link's actions as hub actions; nothing of an invite link touches the microphone.
fn link_actions(
    id: LinkId,
    actions: impl IntoIterator<Item = LinkAction>,
    out: &mut Vec<HubAction>,
) {
    out.extend(
        actions
            .into_iter()
            .filter(|a| !matches!(a, LinkAction::SetMicEnabled { .. }))
            .map(|action| HubAction::Link { link: id, action }),
    );
}

#[derive(Default)]
pub(super) struct InviteState {
    /// A manager asked (and when) and the platform has not opened the invite yet.
    asked: Option<(Inviter, At)>,
    open: Option<Open>,
    /// Ids spent on invites of this process (cancelled, expired or added): never reused.
    made: u8,
}

impl BabyHub {
    /// The pending link of the open invite, if any (its id is stable for the session).
    pub fn pending_invite(&self) -> Option<LinkId> {
        self.invite
            .open
            .as_ref()
            .filter(|o| o.lingering_until.is_none())
            .map(|o| o.id)
    }

    /// The open invite unless it only lingers to tell a declined joiner.
    fn live_open(&self) -> Option<&Open> {
        self.invite
            .open
            .as_ref()
            .filter(|o| o.lingering_until.is_none())
    }

    pub(super) fn is_pending(&self, id: LinkId) -> bool {
        self.invite.open.as_ref().is_some_and(|o| o.id == id)
    }

    /// A trusted manager, or the unlocked baby unit, asked for an invite.
    pub(super) fn on_invite_request(&mut self, from: Inviter, now: At, out: &mut Vec<HubAction>) {
        if let Some(reason) = self.invite_refusal() {
            return self.refuse_invite(from, reason, out);
        }
        self.invite.asked = Some((from, now));
        out.push(HubAction::Emit {
            event: HubEvent::InviteNeeded { by: from },
        });
    }

    fn invite_refusal(&self) -> Option<InviteRefusal> {
        if !self.running {
            Some(InviteRefusal::Unavailable)
        } else if self.invite.asked.is_some() || self.live_open().is_some() {
            Some(InviteRefusal::Busy)
        } else if self.link_count() >= super::MAX_SAVED_PARENT_LINKS {
            Some(InviteRefusal::Full)
        } else if self.next_invite_id().is_none() {
            Some(InviteRefusal::Unavailable)
        } else {
            None
        }
    }

    fn next_invite_id(&self) -> Option<LinkId> {
        let n = self
            .links
            .len()
            .checked_add(usize::from(self.invite.made))?;
        u8::try_from(n).ok().map(LinkId)
    }

    /// A parent hears the refusal as a data message; the baby unit's screen as an event.
    fn refuse_invite(&self, to: Inviter, reason: InviteRefusal, out: &mut Vec<HubAction>) {
        match to {
            Inviter::Parent(link) => {
                self.send_to(link, &DataMessage::InviteRefused { reason }, out);
            }
            Inviter::BabyUnit => out.push(HubAction::Emit {
                event: HubEvent::LocalInviteEnded {
                    reason: local_reason(Some(reason)),
                },
            }),
        }
    }

    /// The platform built the invite the hub asked for: the pending link opens next to the saved
    /// ones and the inviter gets the invite text. An answer nobody asked for is ignored.
    pub(super) fn open_invite(
        &mut self,
        (by, config, invite): (Inviter, LinkConfig, String),
        now: At,
        out: &mut Vec<HubAction>,
    ) {
        // No `running` check: stopping and starting clear `asked` (`reset_invite`), and a request
        // is only taken while running, so an answer that matches `asked` implies a running hub.
        if self.invite.asked.take().map(|(who, _)| who) != Some(by) {
            return;
        }
        debug_assert!(
            self.running,
            "asked is only set by on_invite_request while running"
        );
        // A new invite ends the lingering of a declined one.
        self.drop_lingering(now, out);
        let id = self.next_invite_id();
        let link = Self::pending_link(config);
        let (Some(id), Some(mut link)) = (id, link) else {
            return self.refuse_invite(by, InviteRefusal::Unavailable, out);
        };
        if !self.inviter_here(by) || !(1..=MAX_INVITE_BYTES).contains(&invite.len()) {
            return self.refuse_invite(by, InviteRefusal::Unavailable, out);
        }
        link.join_hub(hub_nonce(self.entropy));
        link.defer_gate_to_hub();
        link.hold_first_pin();
        self.invite.open = Some(Open::new(id, by, link, now));
        self.offer_invite(invite, out);
        let seed = self.entropy ^ u64::from(id.0).wrapping_mul(0xA24B_AED4_963E_E407);
        self.drive_pending(now, LinkInput::Start { entropy: seed }, out);
    }

    /// The pending link is a baby-side link that may never manage; the platform's config is
    /// checked here, not trusted.
    fn pending_link(config: LinkConfig) -> Option<Link> {
        (config.role == Role::Baby && !config.manager)
            .then(|| Link::new(config).ok())
            .flatten()
    }

    /// A parent inviter must still be connected; the baby unit is here by definition.
    fn inviter_here(&self, by: Inviter) -> bool {
        match by {
            Inviter::Parent(link) => self.is_open(link),
            Inviter::BabyUnit => true,
        }
    }

    /// The inviter gets the invite text: a parent as a data message, the baby unit's screen only
    /// as a `LocalInvite*` event (no wire message).
    fn offer_invite(&self, invite: String, out: &mut Vec<HubAction>) {
        let Some(&Open { id, by, since, .. }) = self.invite.open.as_ref() else {
            return;
        };
        // The platform starts the pending link's runner on this, whoever invited.
        out.push(HubAction::Emit {
            event: HubEvent::InviteOpened { link: id },
        });
        match by {
            Inviter::Parent(link) => {
                let offer = DataMessage::InviteOffer {
                    invite: InviteText(invite),
                };
                self.send_to(link, &offer, out);
            }
            Inviter::BabyUnit => out.push(HubAction::Emit {
                event: HubEvent::LocalInviteOffer {
                    invite: InviteText(invite),
                    deadline_ms: since.plus(INVITE_WINDOW_MS).0,
                },
            }),
        }
    }

    /// An input for the pending link. Its microphone and probe actions are dropped: whatever the
    /// link does, nothing opens a sound path to the waiting device.
    pub(super) fn drive_pending(&mut self, now: At, input: LinkInput, out: &mut Vec<HubAction>) {
        let Some(open) = self.invite.open.as_mut() else {
            return;
        };
        let id = open.id;
        let actions = open.link.handle(now.0, input);
        let note = open.link.take_join_note();
        link_actions(
            id,
            actions
                .into_iter()
                .filter(|a| !matches!(a, LinkAction::ProbeTone { .. })),
            out,
        );
        if let Some(note) = note {
            self.on_join_note(note, now, out);
        }
    }

    fn on_join_note(&mut self, note: JoinNote, now: At, out: &mut Vec<HubAction>) {
        let Some(by) = self.live_open().map(|o| o.by) else {
            return;
        };
        match note {
            JoinNote::Joined { name, check } => {
                if let Some(open) = self.invite.open.as_mut() {
                    open.waiting_since = Some(now);
                }
                match by {
                    Inviter::Parent(link) => {
                        let msg = DataMessage::InviteJoined {
                            device_name: name,
                            check,
                        };
                        self.send_to(link, &msg, out);
                    }
                    Inviter::BabyUnit => out.push(HubAction::Emit {
                        event: HubEvent::LocalInviteJoined {
                            device_name: name,
                            check,
                            deadline_ms: now.plus(INVITE_CONFIRM_MS).0,
                        },
                    }),
                }
            }
            JoinNote::Second => self.end_invite(Some(InviteRefusal::Burned), now, out),
            JoinNote::Unusable(reason) => self.end_invite(Some(reason), now, out),
        }
    }

    /// The invite inputs: the platform's answer to `InviteNeeded` and the baby unit's own request,
    /// answer and alive sign.
    pub(super) fn on_invite_input(&mut self, now: At, input: HubInput, out: &mut Vec<HubAction>) {
        match input {
            HubInput::OpenInvite { by, config, invite } => {
                self.open_invite((by, config, invite.0), now, out);
            }
            HubInput::RequestLocalInvite => self.on_invite_request(Inviter::BabyUnit, now, out),
            HubInput::AnswerLocalInvite { accept } => {
                self.on_invite_answer(Inviter::BabyUnit, accept, now, out);
            }
            HubInput::LocalInviteAlive => self.on_local_alive(now),
            _ => {}
        }
    }

    /// The sign that the baby unit's invite screen is in front on the unlocked kiosk.
    fn on_local_alive(&mut self, now: At) {
        // Stamped on whatever is open: only a live baby-unit invite ever reads it (`screen_alive`
        // in the answer and in `inviter_can_decide`), so a parent's or a lingering invite ignores it.
        if let Some(open) = self.invite.open.as_mut() {
            open.alive_at = now;
        }
    }

    /// The requests of the inviter about its own invite: a trusted manager's, or the baby
    /// unit's. An answer of the other kind changes nothing.
    pub(super) fn on_invite_answer(
        &mut self,
        from: Inviter,
        accept: Option<bool>,
        now: At,
        out: &mut Vec<HubAction>,
    ) {
        let mine = self.live_open().filter(|o| o.by == from);
        let Some(open) = mine else {
            return;
        };
        let waiting = open.waiting_since;
        let fresh = open.screen_alive(now);
        match accept {
            // Cancel: the budget stays spent.
            None => self.end_invite(None, now, out),
            // Nobody is at the cot any more as far as the core can tell: nothing is added.
            Some(true) if from == Inviter::BabyUnit && !fresh => self.end_invite(None, now, out),
            Some(true) if waiting.is_some() => self.add_invited(now, out),
            Some(false) if waiting.is_some() => {
                self.end_invite_as(None, LocalInviteEnd::Declined, now, out);
            }
            Some(_) => {}
        }
    }

    /// Ends the open invite: the pending link closes, the joiner's pin is wiped, nothing was
    /// stored. The inviter hears `reason` when there is one.
    pub(super) fn end_invite(
        &mut self,
        reason: Option<InviteRefusal>,
        now: At,
        out: &mut Vec<HubAction>,
    ) {
        self.end_invite_as(reason, local_reason(reason), now, out);
    }

    /// [`Self::end_invite`] with the reason the baby unit's screen is told (a parent hears
    /// `reason` as a refusal, or nothing).
    fn end_invite_as(
        &mut self,
        reason: Option<InviteRefusal>,
        local: LocalInviteEnd,
        now: At,
        out: &mut Vec<HubAction>,
    ) {
        if let Some((Inviter::BabyUnit, _)) = self.invite.asked.take() {
            // Asked, never opened (monitoring stopped before the platform answered).
            out.push(HubAction::Emit {
                event: HubEvent::LocalInviteEnded { reason: local },
            });
        }
        if self
            .invite
            .open
            .as_ref()
            .is_some_and(|o| o.lingering_until.is_some())
        {
            return self.drop_lingering(now, out);
        }
        let Some(mut open) = self.invite.open.take() else {
            return;
        };
        let told = open.link.decline_joiner();
        let linger = open.waiting_since.is_some();
        let released = if linger {
            Vec::new()
        } else {
            open.link.release(now.0)
        };
        link_actions(open.id, told.into_iter().chain(released), out);
        self.tell_ended(&open, reason, local, out);
        if linger {
            open.lingering_until = Some(now.plus(INVITE_DECLINE_LINGER_MS));
            self.invite.open = Some(open);
        }
        self.invite.made = self.invite.made.saturating_add(1);
    }

    /// The inviter hears the end: a parent as `InviteEnded` plus the refusal (when there is
    /// one), the baby unit's screen as one `LocalInviteEnded`.
    fn tell_ended(
        &self,
        open: &Open,
        reason: Option<InviteRefusal>,
        local: LocalInviteEnd,
        out: &mut Vec<HubAction>,
    ) {
        let by = open.by;
        // The platform releases the pending link on this, whoever invited.
        out.push(HubAction::Emit {
            event: HubEvent::InviteEnded {
                link: open.id,
                added: false,
            },
        });
        if by == Inviter::BabyUnit {
            out.push(HubAction::Emit {
                event: HubEvent::LocalInviteEnded { reason: local },
            });
        }
        if let (Inviter::Parent(_), Some(reason)) = (by, reason) {
            self.refuse_invite(by, reason, out);
        }
    }

    /// Releases the link that only lingers to tell a declined joiner, if there is one.
    fn drop_lingering(&mut self, now: At, out: &mut Vec<HubAction>) {
        if self
            .invite
            .open
            .as_ref()
            .is_none_or(|o| o.lingering_until.is_none())
        {
            return;
        }
        let Some(mut open) = self.invite.open.take() else {
            return;
        };
        link_actions(open.id, open.link.release(now.0), out);
    }

    /// "Add": the pending link becomes a saved one and pins the held secret, exactly as a first
    /// pin is pinned; the platform persists it from the link's `ParentPinned` event.
    fn add_invited(&mut self, now: At, out: &mut Vec<HubAction>) {
        // The window of the pin may be over by now: then nothing is added and nothing stays saved.
        if self
            .invite
            .open
            .as_ref()
            .is_none_or(|o| !o.link.can_pin_held())
        {
            return self.end_invite(Some(InviteRefusal::Expired), now, out);
        }
        let Some(open) = self.invite.open.take() else {
            return;
        };
        let (id, by) = (open.id, open.by);
        // The other parents hear of it only now: a request or a refused device changed nothing.
        self.manage_changes = self.manage_changes.saturating_add(1);
        self.grow_to(id, open.link);
        let full = self.places_full_for(id, now.0);
        let actions = self
            .run_link(id, |l| {
                l.set_places_full(full);
                l.confirm_held_pin()
            })
            .unwrap_or_default();
        out.push(HubAction::Emit {
            event: HubEvent::InviteEnded {
                link: id,
                added: true,
            },
        });
        if by == Inviter::BabyUnit {
            out.push(HubAction::Emit {
                event: HubEvent::LocalInviteEnded {
                    reason: LocalInviteEnd::Added,
                },
            });
        }
        for action in actions {
            self.route(id, now.0, action, out);
        }
    }

    /// Puts `link` at index `id` of the members (ids burned before it stay empty slots).
    fn grow_to(&mut self, id: LinkId, mut link: Link) {
        let n = usize::from(id.0);
        self.links.resize_with(n, || None);
        // A new parent starts with the baby's default, not the invite's factory values.
        link.adopt_gate(self.default_gate);
        // Burned slots keep a gate too, so the gates stay index-aligned with the links.
        self.gates
            .resize_with(n, || LinkGate::new(self.default_gate));
        let mut gate = LinkGate::new(self.default_gate);
        gate.restart(hub_nonce(self.entropy));
        self.gates.push(gate);
        self.links.push(Some(link));
        let len = self.links.len();
        self.own_gate.resize(len, false);
        self.other_gate.resize(len, None);
        self.other_parent.resize(len, None);
        self.manage_info.resize(len, None);
        self.held.resize(len, false);
        self.released_since.resize(len, None);
        self.grace.grow(id);
        // The burned ids before `id` are empty slots now, so the next id is `links.len()` again.
        self.invite.made = 0;
    }

    /// Time limits and the inviter going away end the invite.
    pub(super) fn lapse_invite(&mut self, now: At, out: &mut Vec<HubAction>) {
        if self
            .invite
            .asked
            .is_some_and(|(_, at)| now.since(at) >= INVITE_BUILD_MS)
        {
            // The platform never built the invite; the inviter may ask again.
            self.invite.asked = None;
        }
        if let Some(until) = self.invite.open.as_ref().and_then(|o| o.lingering_until) {
            if now >= until {
                self.drop_lingering(now, out);
            }
            return;
        }
        let Some(open) = self.invite.open.as_ref() else {
            return;
        };
        if let Some(local) = open.ran_out(now) {
            self.end_invite_as(Some(InviteRefusal::Expired), local, now, out);
        } else if !self.inviter_can_decide(open, now) {
            // Gone, or no longer allowed to manage: nobody may add the device any more.
            self.end_invite(None, now, out);
        }
    }

    /// A parent: connected and still a manager. The baby unit: its screen reported in the last
    /// [`INVITE_ALIVE_MS`], so no parent has to be connected (the party case).
    fn inviter_can_decide(&self, open: &Open, now: At) -> bool {
        match open.by {
            Inviter::Parent(link) => {
                self.is_open(link) && self.link(link).is_some_and(Link::is_manager)
            }
            Inviter::BabyUnit => open.screen_alive(now),
        }
    }

    /// Forgets everything of the invite when monitoring starts or stops.
    pub(super) fn reset_invite(&mut self, now: At, out: &mut Vec<HubAction>) {
        self.end_invite(None, now, out);
    }
}

#[cfg(test)]
impl BabyHub {
    /// The waiting device answers the pending link's heartbeats, as a real joiner does.
    pub(super) fn keep_pending_alive_for_test(&mut self, now: At) {
        if let Some(open) = self.invite.open.as_mut() {
            open.link.keep_alive_for_test(now.0);
        }
    }

    /// A device proved the pending invite and sent its pin.
    pub(crate) fn join_pending_for_test(
        &mut self,
        name: &crate::link::ParentName,
        check: Option<crate::link::CheckCode>,
        secret: &crate::pairing::ParentSecret,
    ) {
        if let Some(open) = self.invite.open.as_mut() {
            open.link.join_for_test(name, check, secret);
        }
    }
}

/// What the baby unit's screen is told for a refusal (`None`: the invite was cancelled).
fn local_reason(reason: Option<InviteRefusal>) -> LocalInviteEnd {
    match reason {
        None | Some(InviteRefusal::Unavailable) => LocalInviteEnd::Cancelled,
        Some(InviteRefusal::Busy) => LocalInviteEnd::Busy,
        Some(InviteRefusal::Full) => LocalInviteEnd::Full,
        Some(InviteRefusal::Burned) => LocalInviteEnd::Burned,
        Some(InviteRefusal::Expired) => LocalInviteEnd::Expired,
        Some(InviteRefusal::Unnamed) => LocalInviteEnd::Unnamed,
        Some(InviteRefusal::Unsupported) => LocalInviteEnd::Unsupported,
    }
}
