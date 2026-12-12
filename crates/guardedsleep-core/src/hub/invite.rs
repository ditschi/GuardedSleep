//! Invite a parent device (`parent-invites-parent`): what the baby unit does when a trusted
//! manager asks for an invite. The decisions live here once; the platform builds the fresh PSK
//! and the invite text when the hub asks for them (`HubEvent::InviteNeeded`), shows nothing on
//! its own and persists the new pairing only when the hub emits its pin after "Add".
//!
//! The pending link is a distinct state, not a normal link with a flag: it lives outside
//! `links`, has a stable id the hub never reuses, receives no audio, no microphone path and no
//! status, takes no part in grace or the gate, and keeps the joiner's pin in memory only.

use super::{BabyHub, HubAction, HubEvent, LinkId, hub_nonce};
use crate::invite::MAX_INVITE_BYTES;
use crate::link::{JoinNote, Link, LinkAction, LinkConfig, LinkInput};
use crate::protocol::{DataMessage, InviteRefusal, MAX_MANAGE_CHANGES};

/// How long an invite is valid (the baby invite's 5 minutes).
pub const INVITE_WINDOW_MS: u64 = 5 * 60 * 1_000;
/// How long the inviter has to answer after a device proved the invite.
pub const INVITE_CONFIRM_MS: u64 = 2 * 60 * 1_000;

/// The one open invite: its pending link and who asked.
pub(super) struct Open {
    id: LinkId,
    by: LinkId,
    link: Link,
    since: u64,
    /// When a device proved the invite and waits for the inviter's answer.
    waiting_since: Option<u64>,
}

#[derive(Default)]
pub(super) struct InviteState {
    /// A manager asked and the platform has not opened the invite yet.
    asked: Option<LinkId>,
    open: Option<Open>,
    /// Ids spent on invites of this process (cancelled, expired or added): never reused.
    made: u8,
}

impl BabyHub {
    /// The pending link of the open invite, if any (its id is stable for the session).
    pub fn pending_invite(&self) -> Option<LinkId> {
        self.invite.open.as_ref().map(|o| o.id)
    }

    pub(super) fn is_pending(&self, id: LinkId) -> bool {
        self.pending_invite() == Some(id)
    }

    /// A trusted manager asked for an invite.
    pub(super) fn on_invite_request(&mut self, from: LinkId, out: &mut Vec<HubAction>) {
        if let Some(reason) = self.invite_refusal() {
            return self.refuse_invite(from, reason, out);
        }
        self.manage_changes += 1;
        self.invite.asked = Some(from);
        out.push(HubAction::Emit {
            event: HubEvent::InviteNeeded { by: from },
        });
    }

    fn invite_refusal(&self) -> Option<InviteRefusal> {
        if !self.running {
            Some(InviteRefusal::Unavailable)
        } else if self.manage_changes >= MAX_MANAGE_CHANGES {
            Some(InviteRefusal::NoMoreChanges)
        } else if self.invite.asked.is_some() || self.invite.open.is_some() {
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

    fn refuse_invite(&self, to: LinkId, reason: InviteRefusal, out: &mut Vec<HubAction>) {
        self.send_to(to, &DataMessage::InviteRefused { reason }, out);
    }

    /// The platform built the invite the hub asked for: the pending link opens next to the saved
    /// ones and the inviter gets the invite text. An answer nobody asked for is ignored.
    pub(super) fn open_invite(
        &mut self,
        (by, config, invite): (LinkId, LinkConfig, String),
        now: u64,
        out: &mut Vec<HubAction>,
    ) {
        if self.invite.asked.take() != Some(by) || !self.running {
            return;
        }
        let id = self.next_invite_id();
        let link = Link::new(config).ok();
        let (Some(id), Some(mut link)) = (id, link) else {
            return self.refuse_invite(by, InviteRefusal::Unavailable, out);
        };
        if invite.is_empty() || invite.len() > MAX_INVITE_BYTES || !self.is_open(by) {
            return self.refuse_invite(by, InviteRefusal::Unavailable, out);
        }
        link.join_hub(hub_nonce(self.entropy));
        link.defer_gate_to_hub();
        link.hold_first_pin();
        self.invite.open = Some(Open {
            id,
            by,
            link,
            since: now,
            waiting_since: None,
        });
        out.push(HubAction::Emit {
            event: HubEvent::InviteOpened { link: id },
        });
        self.send_to(by, &DataMessage::InviteOffer { invite }, out);
        let seed = self.entropy ^ u64::from(id.0).wrapping_mul(0xA24B_AED4_963E_E407);
        self.drive_pending(now, LinkInput::Start { entropy: seed }, out);
    }

    /// An input for the pending link. Its microphone and probe actions are dropped: whatever the
    /// link does, nothing opens a sound path to the waiting device.
    pub(super) fn drive_pending(&mut self, now: u64, input: LinkInput, out: &mut Vec<HubAction>) {
        let Some(open) = self.invite.open.as_mut() else {
            return;
        };
        let id = open.id;
        let actions = open.link.handle(now, input);
        let note = open.link.take_join_note();
        for action in actions {
            if !matches!(
                action,
                LinkAction::SetMicEnabled { .. } | LinkAction::ProbeTone { .. }
            ) {
                out.push(HubAction::Link { link: id, action });
            }
        }
        if let Some(note) = note {
            self.on_join_note(note, now, out);
        }
    }

    fn on_join_note(&mut self, note: JoinNote, now: u64, out: &mut Vec<HubAction>) {
        let Some(by) = self.invite.open.as_ref().map(|o| o.by) else {
            return;
        };
        match note {
            JoinNote::Joined { name, check } => {
                if let Some(open) = self.invite.open.as_mut() {
                    open.waiting_since = Some(now);
                }
                let msg = DataMessage::InviteJoined {
                    device_name: name,
                    check,
                };
                self.send_to(by, &msg, out);
            }
            JoinNote::Second => self.end_invite(Some(InviteRefusal::Burned), now, out),
            JoinNote::Unusable(reason) => self.end_invite(Some(reason), now, out),
        }
    }

    /// The requests of a trusted manager about its invite.
    pub(super) fn on_invite_answer(
        &mut self,
        from: LinkId,
        accept: Option<bool>,
        now: u64,
        out: &mut Vec<HubAction>,
    ) {
        let mine = self.invite.open.as_ref().filter(|o| o.by == from);
        let Some(open) = mine else {
            return;
        };
        match accept {
            // Cancel: the budget stays spent.
            None => self.end_invite(None, now, out),
            Some(true) if open.waiting_since.is_some() => self.add_invited(now, out),
            Some(false) if open.waiting_since.is_some() => self.end_invite(None, now, out),
            Some(_) => {}
        }
    }

    /// Ends the open invite: the pending link closes, the joiner's pin is wiped, nothing was
    /// stored. The inviter hears `reason` when there is one.
    pub(super) fn end_invite(
        &mut self,
        reason: Option<InviteRefusal>,
        now: u64,
        out: &mut Vec<HubAction>,
    ) {
        self.invite.asked = None;
        let Some(mut open) = self.invite.open.take() else {
            return;
        };
        let told = open.link.decline_joiner();
        for action in told.into_iter().chain(open.link.release(now)) {
            if !matches!(action, LinkAction::SetMicEnabled { .. }) {
                out.push(HubAction::Link {
                    link: open.id,
                    action,
                });
            }
        }
        self.invite.made = self.invite.made.saturating_add(1);
        out.push(HubAction::Emit {
            event: HubEvent::InviteEnded {
                link: open.id,
                added: false,
            },
        });
        if let Some(reason) = reason {
            self.refuse_invite(open.by, reason, out);
        }
    }

    /// "Add": the pending link becomes a saved one and pins the held secret, exactly as a first
    /// pin is pinned; the platform persists it from the link's `ParentPinned` event.
    fn add_invited(&mut self, now: u64, out: &mut Vec<HubAction>) {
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
        let id = open.id;
        self.grow_to(id, open.link);
        let full = self.places_full_for(id, now);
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
        for action in actions {
            self.route(id, now, action, out);
        }
    }

    /// Puts `link` at index `id` of the members (ids burned before it stay empty slots).
    fn grow_to(&mut self, id: LinkId, link: Link) {
        let n = usize::from(id.0);
        self.links.resize_with(n, || None);
        self.links.push(Some(link));
        let len = self.links.len();
        self.other_parent.resize(len, None);
        self.manage_info.resize(len, None);
        self.held.resize(len, false);
        self.released_since.resize(len, None);
        self.grace.grow(id);
        self.invite.made = u8::try_from(len.saturating_sub(self.links.len())).unwrap_or(0);
    }

    /// Time limits and the inviter going away end the invite.
    pub(super) fn lapse_invite(&mut self, now: u64, out: &mut Vec<HubAction>) {
        let Some(open) = self.invite.open.as_ref() else {
            return;
        };
        let expired = now.saturating_sub(open.since) >= INVITE_WINDOW_MS
            || open
                .waiting_since
                .is_some_and(|t| now.saturating_sub(t) >= INVITE_CONFIRM_MS);
        if expired {
            self.end_invite(Some(InviteRefusal::Expired), now, out);
        } else if !self.is_open(open.by) {
            self.end_invite(None, now, out);
        }
    }

    /// Forgets everything of the invite when monitoring starts or stops.
    pub(super) fn reset_invite(&mut self, now: u64, out: &mut Vec<HubAction>) {
        self.end_invite(None, now, out);
    }
}

#[cfg(test)]
impl BabyHub {
    /// A device proved the pending invite and sent its pin.
    pub(crate) fn join_pending_for_test(&mut self, name: &str, check: Option<&str>, byte: u8) {
        if let Some(open) = self.invite.open.as_mut() {
            use crate::link::{CheckCode, ParentName};
            let secret = crate::pairing::ParentSecret {
                bytes: vec![byte; crate::pairing::PARENT_SECRET_LEN],
            };
            let check = check.map(|c| CheckCode(c.to_owned()));
            open.link
                .join_for_test(&ParentName(name.to_owned()), check, &secret);
        }
    }
}
