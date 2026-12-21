//! `BabyHub`: the sans-IO owner of every baby `Link` of a baby unit with up to two parent pairings
//! (`multi-parent-pairings`, design section 2). Platforms feed [`HubInput`]s and execute the
//! [`HubAction`]s; they never start, stop or prioritise links themselves. Mailbox ids and attempt
//! handles are link-local, so every [`LinkAction`] comes tagged with the [`LinkId`] it belongs to,
//! and so does every input that carries such an id.
//!
//! Slice a: one link per pairing, hub-wide inputs (start, stop, tick, the shared microphone level,
//! phone settings) reach every link, the microphone is opened per link, and the noise events of
//! all links carry one id (the links run the same gate on the same samples and share one start
//! entropy, so one event has one id on every link). Release, grace, join window and the child state
//! rules live in `child_state.rs`; the rest follows in later slices.

// Hub logic runs on peer-driven state: return values instead of panicking (AGENTS.md section 5.3).
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use serde::{Deserialize, Serialize};

use crate::link::{
    ChildInbound, GateOutcome, Link, LinkAction, LinkConfig, LinkInput, LinkState, LinkStatus,
};
use crate::noise::{DEFAULT_WINDOW, GateParams};
use crate::protocol::{DataMessage, GateRelation, NoiseEventRef, OtherParent, Role};
use crate::session::ConfigError;
use crate::talk::TalkArbiter;
use crate::time::DurationMs;

mod child_state;
mod default_gate;
#[cfg(test)]
mod forget_tests;
mod gate;
mod grace;
mod invite;
mod log;
mod loud_child;
mod manage;
mod places;
mod probe;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
mod tombstone;
mod waves;
use child_state::ChildHub;
use gate::LinkGate;
use grace::{At, Grace, Step, View};
pub use grace::{
    JOIN_WINDOW_MS, MAX_PARENT_REJOINS, PARENT_GRACE_MS, REJOIN_WINDOW_MS, RELEASED_PROBE_EVERY_MS,
    RELEASED_PROBE_OPEN_MS,
};
use log::AlertLog;
use places::{Decision, SlotView, places};
use probe::ProbeWindow;
pub use tombstone::{MAX_TOMBSTONES, TOMBSTONE_TTL_S, TombstoneEnd};

/// The nonce of the event ids of one run, drawn from the run's entropy.
fn hub_nonce(entropy: u64) -> u32 {
    u32::try_from((entropy ^ (entropy >> 32)) & 0xFFFF_FFFF).unwrap_or(0)
}

/// How many saved parent pairings (links) one baby hub holds (`baby-hub-five-parents`); tombstones
/// come on top, at most [`MAX_TOMBSTONES`].
pub const MAX_SAVED_PARENT_LINKS: usize = 10;
pub use places::MAX_TRUSTED_PARENT_LINKS;

/// A hub-local link id: the position of the pairing in [`HubConfig::links`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct LinkId(pub u8);

/// One baby [`LinkConfig`] per saved parent pairing (1 to 5, distinct PSKs, each with its own
/// seed).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct HubConfig {
    pub links: Vec<LinkConfig>,
}

// `LinkConfig` redacts its secrets in `Debug`; the hub config adds nothing.
impl std::fmt::Debug for HubConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HubConfig")
            .field("links", &self.links)
            .finish()
    }
}

/// The hub's inputs. Link-local ids (mailbox, attempt) only travel inside [`HubInput::Link`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HubInput {
    /// Starts monitoring: every link starts.
    Start {
        entropy: u64,
    },
    /// Stops monitoring on purpose: every link announces it and closes.
    Stop,
    Tick,
    /// Opens every released link's mailboxes for 2 minutes, from the unlocked baby unit's UI or
    /// for a `reopen_join` message of a trusted parent (`multi-parent-pairings`, "Rejoin
    /// limits"): nothing happens while a rejoin window is open or no link is released.
    ReopenJoin,
    /// The baby unit's "Reset all parents": every link's own gate values go and all follow the
    /// baby's default again (`parent-adjusts-sensitivity` D9, slice 8).
    ResetAllParents,
    /// The shared microphone's level; every link's gate sees the same samples.
    AudioLevel {
        rms: f64,
    },
    /// A hub-wide input that every link takes (wall clock, network, phone status, gate
    /// settings, ...).
    Shared {
        input: LinkInput,
    },
    /// Forgets a parent link that is not connected: it closes for good, without a stop notice
    /// (`baby-hub-five-parents`, design section 5). Refused for a trusted link.
    ForgetLink {
        link: LinkId,
    },
    /// The platform built the invite the hub asked for (`HubEvent::InviteNeeded`): a fresh baby
    /// config (new PSK, new mailboxes) and the invite text that holds it. Ignored when nobody
    /// asked (`parent-invites-parent`).
    OpenInvite {
        by: LinkId,
        config: LinkConfig,
        invite: crate::protocol::InviteText,
    },
    /// The baby device's switch "May manage this baby device" for one parent pairing: it takes
    /// effect on the running link at once and touches nothing else (`parent-manager-role`). Only
    /// the unlocked baby device sends it; no parent message maps to it.
    SetManager {
        link: LinkId,
        manager: bool,
    },
    /// The baby unit's user saved or renamed the parent device of `link`: the name wins over the
    /// announced one in the child-state lines from the next message on. Empty clears it. Only the
    /// unlocked baby unit sends it; no parent message maps to it.
    SetSavedName {
        link: LinkId,
        name: String,
    },
    /// An input of one parent link: mailbox events, attempt events, the parent's data.
    Link {
        link: LinkId,
        input: LinkInput,
    },
}

impl HubInput {
    /// The hub input for a link input of `link`'s platform: hub-wide inputs become their hub
    /// form, the rest stays with the link. For a host that drives a hub through per-link input
    /// streams.
    pub fn from_link(link: LinkId, input: LinkInput) -> Self {
        match input {
            LinkInput::Start { entropy } => Self::Start { entropy },
            LinkInput::Stop => Self::Stop,
            LinkInput::Tick => Self::Tick,
            LinkInput::AudioLevel { rms } => Self::AudioLevel { rms },
            other if is_hub_wide(&other) => Self::Shared { input: other },
            other => Self::Link { link, input: other },
        }
    }
}

/// The inputs about the phone, not about one parent link.
fn is_hub_wide(input: &LinkInput) -> bool {
    matches!(
        input,
        LinkInput::WallClock { .. }
            | LinkInput::NetworkAvailable
            | LinkInput::DeviceStatus { .. }
            | LinkInput::SetNoiseGate { .. }
            | LinkInput::SetAudioTail { .. }
            | LinkInput::SetMicrophoneAllowed { .. }
            | LinkInput::AmbientFrames { .. }
    )
}

/// The hub's actions: the link actions with their link, the microphone per link, hub events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HubAction {
    /// An action of one parent link. Mailbox ids and attempt handles are local to that link.
    Link {
        link: LinkId,
        action: LinkAction,
    },
    /// Open or close the audio of one link (replaces `set_mic_enabled`). One microphone serves
    /// every link; the platform keeps it open while any link is enabled.
    SetMic {
        link: LinkId,
        enabled: bool,
    },
    Emit {
        event: HubEvent,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HubEvent {
    /// How many parent devices are connected and the state of each link, on change.
    Status { status: HubStatus },
    /// The hub let go of a parent's link without a stop notice (grace period over, or the parent
    /// stopped on purpose while another parent is connected).
    LinkReleased {
        link: LinkId,
        /// Why, when it is more than the grace period or a stop (`places_full`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<ReleaseReason>,
    },
    /// A link was forgotten for good (`ForgetLink`).
    LinkForgotten { link: LinkId },
    /// A manager removed the link's parent device (`parent-manager-role`): the platform deletes
    /// the saved pairing's name and permission of exactly this link, and its stored secret too
    /// unless a [`HubEvent::TombstoneKept`] for the same link came just before.
    ParentRemoved { link: LinkId },
    /// The removed pairing stays as a tombstone (`parent-manager-role` D4): the platform keeps its
    /// sealed record, now marked removed at `removed_at_s` (Unix seconds), and loads it again as
    /// a tombstone link at the next start. Sent only when the hub knew the wall clock.
    TombstoneKept { link: LinkId, removed_at_s: u64 },
    /// A tombstone is over (delivered, expired or dropped for a newer one): the platform deletes
    /// its sealed record.
    TombstoneEnded { link: LinkId, reason: TombstoneEnd },
    /// `ForgetLink` was refused: the link is trusted.
    ForgetRefused { link: LinkId },
    /// The manager link `by` asked to invite a parent device: the platform builds a fresh
    /// pairing and answers with `HubInput::OpenInvite` (`parent-invites-parent`).
    InviteNeeded { by: LinkId },
    /// The invite is open: `link` is its pending link (not a saved one yet).
    InviteOpened { link: LinkId },
    /// The invite is over. `added`: the device was added and `link` is now a saved link whose
    /// pin the platform persists; otherwise nothing of it was stored.
    InviteEnded { link: LinkId, added: bool },
    /// The two resume bits of every link (in link order), on change. The platform persists them
    /// and hands them back with `set_resume` at the start that resumes a session after the
    /// process died.
    Resume { links: Vec<LinkResume> },
}

/// Why the hub let go of a link, when the reason is not the usual one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum ReleaseReason {
    /// Both places were taken when this parent proved itself; it was told `places_full`.
    PlacesFull,
}

/// The state of one parent link as the baby unit shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HubLinkState {
    /// The hub is not monitoring.
    Stopped,
    /// Waiting for a parent that has not connected yet in this run.
    Waiting,
    Connected,
    /// A parent that was connected is down; the link keeps retrying.
    Recovering,
    /// The parent stopped monitoring on purpose; the link waits for a new session.
    PeerStopped,
    /// The link needs the user (its sticky failure).
    Failed,
    /// The hub released the link; its parent sees an outage.
    Released,
    /// A device on this pairing could not show the pin: only pairing again helps. Not a
    /// connected parent and not an outage that is retried.
    NeedsPairAgain,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct HubLinkStatus {
    pub link: LinkId,
    pub state: HubLinkState,
    /// The baby device lets this parent pairing manage it. Shown on the baby device only: no
    /// message to a parent, relay frame or log line carries it.
    pub manager: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct HubStatus {
    /// Parent devices connected right now.
    pub connected: u8,
    /// Saved parent pairings of this hub.
    pub total: u8,
    pub links: Vec<HubLinkStatus>,
}

/// What the platform persisted about one pairing before the baby process died
/// (`multi-parent-pairings`, design section 2 "Resume"). Two non-secret bits.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct LinkResume {
    /// The link was trusted or in its grace period when the process died: it starts in grace.
    pub in_grace: bool,
    /// The link was trusted at some point of the session (cleared only by a user start, stop or
    /// forget): a released link with it keeps its probe.
    pub trusted_in_session: bool,
}

/// One to [`MAX_SAVED_PARENT_LINKS`] saved links and at most [`MAX_TOMBSTONES`] tombstones, all of
/// them baby links.
fn is_valid_hub_shape(cfg: &HubConfig) -> bool {
    let tombstones = cfg
        .links
        .iter()
        .filter(|l| l.removed_at_s.is_some())
        .count();
    let saved = cfg.links.len() - tombstones;
    (1..=MAX_SAVED_PARENT_LINKS).contains(&saved)
        && tombstones <= MAX_TOMBSTONES
        && cfg.links.iter().all(|l| l.role == Role::Baby)
}

pub struct BabyHub {
    /// One member per saved pairing; a forgotten member is the tombstone `None` (it holds no key
    /// material) and keeps its index, so link ids stay stable.
    links: Vec<Option<Link>>,
    /// The one talk arbitration of the hub (one talker, budget, noise pause), lent to
    /// the link that is driven.
    talk: TalkArbiter,
    running: bool,
    last_status: Option<HubStatus>,
    last_resume: Option<Vec<LinkResume>>,
    /// What each link's parent was last told about the other parent device.
    other_parent: Vec<Option<OtherParent>>,
    /// What each link's parent was last told about the other parent's gate.
    other_gate: Vec<Option<GateRelation>>,
    /// The baby's own gate settings: the values of every link without values of its own, and of
    /// every parent paired later (`default_gate`).
    default_gate: GateParams,
    /// Whether a link's parent asked for values of its own, so the default does not reach it.
    own_gate: Vec<bool>,
    /// What each link's parent was last told of its permission.
    manage_info: Vec<Option<(bool, u8)>>,
    /// The child state lease and its relay (never survives a restart).
    child: ChildHub,
    /// The probe tone of a test alert: the other links stay closed while it runs.
    probe: ProbeWindow,
    /// The links whose audio the probe window closed or kept closed, to open again after it.
    held: Vec<bool>,
    /// Which links are released, and the grace periods running.
    grace: Grace,
    /// The join-window waves: the pairings that wait for their turn to start.
    waves: waves::Waves,
    /// One noise gate per link on the shared samples, each with its own parameters and event
    /// numbers (`parent-adjusts-sensitivity`, design D7). Index = link id.
    gates: Vec<LinkGate>,
    /// The noise events of the run, for the links that were released while they happened.
    alerts: AlertLog,
    /// Since when each link is released (until it is trusted again).
    released_since: Vec<Option<u64>>,
    /// The entropy of this run; a link started again draws a seed from it.
    entropy: u64,
    restarts: u64,
    /// The persisted bits for the start that resumes a session.
    resume: Option<Vec<LinkResume>>,
    /// Rejoin windows the parent links opened in this session (at most [`MAX_PARENT_REJOINS`]).
    parent_rejoins: u8,
    /// Manage actions done in this session: a count for the notice, never a limit.
    manage_changes: u8,
    /// The open invite, if any (`parent-invites-parent`).
    invite: invite::InviteState,
    /// The platform's last wall clock (Unix seconds) and the hub's clock when it arrived: a
    /// tombstone is made and expires only against a known wall clock.
    wall: Option<(u64, u64)>,
}

/// The requests a driven link left behind for the hub.
struct AfterDrive {
    child: Option<ChildInbound>,
    child_dropped: u32,
    rejoin: bool,
    refused: bool,
    /// The gate this link's parent set over its own link.
    own_gate: Option<GateParams>,
}

impl BabyHub {
    /// One to five distinct baby pairings. The pairing store refuses a sixth parent pairing before
    /// monitoring, so a start never fails on the number of links.
    pub fn new(cfg: HubConfig) -> Result<Self, ConfigError> {
        if !is_valid_hub_shape(&cfg) {
            return Err(ConfigError::InvalidHub);
        }
        let mut links: Vec<Link> = Vec::with_capacity(cfg.links.len());
        let mut gates = Vec::with_capacity(cfg.links.len());
        let mut default_gate = None;
        for lc in cfg.links {
            let mut link = Link::new(lc)?;
            // Two links with one room would be one pairing twice.
            if links.iter().any(|l| l.room_id() == link.room_id()) {
                return Err(ConfigError::InvalidHub);
            }
            link.join_hub(0);
            link.defer_gate_to_hub();
            // The first pairing's configuration is the baby's default.
            default_gate.get_or_insert(link.gate_params());
            gates.push(LinkGate::new(link.gate_params()));
            links.push(link);
        }
        let default_gate = default_gate.ok_or(ConfigError::InvalidHub)?;
        Ok(Self {
            gates,
            other_parent: vec![None; links.len()],
            other_gate: vec![None; links.len()],
            default_gate,
            own_gate: vec![false; links.len()],
            manage_info: vec![None; links.len()],
            child: ChildHub::new(links.len()),
            probe: ProbeWindow::default(),
            held: vec![false; links.len()],
            grace: Grace::new(links.len()),
            waves: waves::Waves::default(),
            alerts: AlertLog::default(),
            released_since: vec![None; links.len()],
            entropy: 0,
            restarts: 0,
            resume: None,
            parent_rejoins: 0,
            manage_changes: 0,
            invite: invite::InviteState::default(),
            wall: None,
            links: links.into_iter().map(Some).collect(),
            talk: TalkArbiter::default(),
            running: false,
            last_status: None,
            last_resume: None,
        })
    }

    /// The persisted resume bits of the links (in link order), to be set before the start that
    /// resumes a session after process death. The next start consumes it; a start without it is
    /// a fresh session with a join window.
    pub fn set_resume(&mut self, resume: &[LinkResume]) {
        self.resume = Some(resume.to_vec());
    }

    /// Whether monitoring is on (between `start` and `stop`).
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Whether member `link` still holds a `Link` (a forgotten member must not).
    #[cfg(test)]
    pub(crate) fn holds_link(&self, link: LinkId) -> bool {
        self.link(link).is_some()
    }

    /// The saved pairings the hub still holds (forgotten ones and tombstones are not counted).
    pub fn link_count(&self) -> usize {
        self.links
            .iter()
            .flatten()
            .filter(|l| !l.is_tombstone())
            .count()
    }

    fn link(&self, id: LinkId) -> Option<&Link> {
        self.links.get(usize::from(id.0)).and_then(Option::as_ref)
    }

    /// A saved pairing: not forgotten and not a tombstone.
    fn live(&self, id: LinkId) -> Option<&Link> {
        self.link(id).filter(|l| !l.is_tombstone())
    }

    /// The PSK-derived room id of one link.
    pub fn room_id(&self, link: LinkId) -> Option<&str> {
        self.link(link).map(Link::room_id)
    }

    /// The status of one link's own state machine.
    pub fn link_status(&self, link: LinkId) -> Option<&LinkStatus> {
        self.link(link).and_then(Link::status)
    }

    /// The id of the latest noise event of this run on any link's gate (`None` before the first
    /// event of a run). Every gate numbers its events under the one nonce of the run, so a number
    /// alone does not tell whose gate opened it; links with equal gates see the same id.
    pub fn current_event(&self) -> Option<NoiseEventRef> {
        self.gates
            .iter()
            .filter_map(LinkGate::event)
            .max_by_key(|e| e.seq)
    }

    /// The id of the noise event one link holds (`None` before its first event of a run).
    pub fn link_event(&self, link: LinkId) -> Option<NoiseEventRef> {
        self.link(link).and_then(Link::current_event)
    }

    pub fn status(&self) -> Option<&HubStatus> {
        self.last_status.as_ref()
    }

    pub fn handle(&mut self, now_ms: u64, input: HubInput) -> Vec<HubAction> {
        let mut out = Vec::new();
        self.note_wall_clock(now_ms, &input);
        match input {
            HubInput::Start { entropy } => self.on_start(now_ms, entropy, &mut out),
            HubInput::Stop => self.on_stop(now_ms, &mut out),
            HubInput::Tick => self.drive_all(now_ms, &LinkInput::Tick, &mut out),
            HubInput::ReopenJoin => self.reopen_join(now_ms, &mut out),
            input @ (HubInput::AudioLevel { .. }
            | HubInput::ResetAllParents
            | HubInput::Shared { .. }
            | HubInput::SetManager { .. }
            | HubInput::SetSavedName { .. }) => {
                self.on_hub_wide(now_ms, input, &mut out);
            }
            HubInput::Link { link, input } => self.drive(link, now_ms, input, &mut out),
            HubInput::ForgetLink { link } => self.forget_link(link, now_ms, &mut out),
            HubInput::OpenInvite { by, config, invite } => {
                self.open_invite((by, config, invite.0), now_ms, &mut out);
            }
        }
        self.settle(now_ms, &mut out);
        self.lapse_tombstones(now_ms, &mut out);
        self.emit_status(&mut out);
        self.emit_resume(&mut out);
        out
    }

    /// What follows every input of a running hub: grace, waves, shared state and the timeouts.
    fn settle(&mut self, now_ms: u64, out: &mut Vec<HubAction>) {
        if !self.running {
            return;
        }
        self.apply_grace(now_ms, out);
        self.open_waves(now_ms, out);
        self.sync_other_parent(now_ms, out);
        self.sync_manage_info(now_ms, out);
        self.settle_child_state(now_ms, out);
        self.lapse_invite(now_ms, out);
        self.end_probe(now_ms, out);
    }

    /// Changes the permission of a live member; a forgotten or unknown link is ignored.
    fn set_manager(&mut self, link: LinkId, manager: bool) {
        if let Some(member) = self
            .links
            .get_mut(usize::from(link.0))
            .and_then(Option::as_mut)
        {
            member.set_manager(manager);
        }
    }

    /// Changes the saved name of a live member; a forgotten or unknown link is ignored.
    fn set_saved_name(&mut self, link: LinkId, name: &str) {
        if let Some(member) = self
            .links
            .get_mut(usize::from(link.0))
            .and_then(Option::as_mut)
        {
            member.set_saved_name(name);
        }
    }

    /// The audio level and the phone-wide inputs reach every link.
    fn on_hub_wide(&mut self, now_ms: u64, input: HubInput, out: &mut Vec<HubAction>) {
        match input {
            HubInput::AudioLevel { rms } => {
                self.alerts.sample(now_ms);
                self.child.last_sample = Some(now_ms);
                self.drive_all(now_ms, &LinkInput::AudioLevel { rms }, out);
                self.run_gate(now_ms, out);
            }
            HubInput::Shared { input } => {
                if let LinkInput::SetNoiseGate {
                    threshold,
                    hold_ms,
                    window_ms,
                } = input
                {
                    self.set_default(
                        now_ms,
                        GateParams {
                            threshold,
                            hold: DurationMs::new(hold_ms),
                            window: window_ms.map_or_else(
                                || DEFAULT_WINDOW.max(DurationMs::new(hold_ms.saturating_mul(2))),
                                DurationMs::new,
                            ),
                        },
                        out,
                    );
                } else {
                    self.drive_all(now_ms, &input, out);
                }
                self.follow_gate_settings(&input);
            }
            HubInput::SetManager { link, manager } => self.set_manager(link, manager),
            HubInput::SetSavedName { link, name } => self.set_saved_name(link, &name),
            HubInput::ResetAllParents => self.reset_all_parents(now_ms, out),
            _ => {}
        }
    }

    fn on_start(&mut self, now_ms: u64, entropy: u64, out: &mut Vec<HubAction>) {
        if self.running {
            return;
        }
        self.running = true;
        self.child.reset();
        self.reset_probe();
        self.other_parent.fill(None);
        self.other_gate.fill(None);
        self.manage_info.fill(None);
        self.grace.clear(At(now_ms));
        self.alerts.clear();
        self.released_since.fill(None);
        self.parent_rejoins = 0;
        self.manage_changes = 0;
        self.reset_invite(now_ms, out);
        if let Some(resume) = self.resume.take() {
            self.grace.resume(At(now_ms), &resume);
        }
        self.entropy = entropy;
        self.restarts = 0;
        for gate in &mut self.gates {
            gate.restart(hub_nonce(entropy));
        }
        self.start_links(now_ms, entropy, out);
    }

    fn on_stop(&mut self, now_ms: u64, out: &mut Vec<HubAction>) {
        if !self.running {
            return;
        }
        self.reset_invite(now_ms, out);
        self.drive_all(now_ms, &LinkInput::Stop, out);
        self.running = false;
        self.waves.clear();
        self.child.reset();
        self.reset_probe();
        // A user stop ends the session: nothing is left to resume (`trusted_in_session` included).
        self.grace.clear(At(now_ms));
    }

    /// Starts the pairings whose turn has come (`waves`): one per trusted link, the next wave
    /// after the pause.
    fn open_waves(&mut self, now: u64, out: &mut Vec<HubAction>) {
        let trusted: Vec<bool> = self
            .links
            .iter()
            .map(|l| l.as_ref().is_some_and(Link::peer_open))
            .collect();
        let links = &self.links;
        let due = self.waves.due(now, &trusted, |i| {
            links.get(usize::from(i)).is_some_and(Option::is_some)
        });
        for n in due {
            self.run_step(Step::Open(LinkId(n)), now, out);
        }
    }

    /// Releases and reopens links by the rules of [`Grace`].
    fn apply_grace(&mut self, now: u64, out: &mut Vec<HubAction>) {
        let views: Vec<View> = self
            .links
            .iter()
            .map(|l| View {
                open: l.as_ref().is_some_and(Link::peer_open),
                peer_stopped: l
                    .as_ref()
                    .is_some_and(|l| link_state(l) == HubLinkState::PeerStopped),
            })
            .collect();
        for step in self.grace.observe(At(now), &views) {
            self.run_step(step, now, out);
        }
        for (i, since) in self.released_since.iter_mut().enumerate() {
            let id = LinkId(u8::try_from(i).unwrap_or(u8::MAX));
            if !self.grace.is_released(id) {
                *since = None;
            }
        }
    }

    /// Forgets a parent link that is not connected: the attempt, the mailboxes and the room close
    /// for good without a stop notice, the member is dropped (its key material is wiped by
    /// `Link`'s `Drop`) and keeps only its index. A trusted link is refused. Nothing happens for
    /// an id that is unknown or forgotten already.
    fn forget_link(&mut self, id: LinkId, now: u64, out: &mut Vec<HubAction>) {
        if self.link(id).is_none() {
            return;
        }
        if self.is_tombstone(id) {
            // "Forget all" purges the tombstones too.
            self.end_tombstone(id, TombstoneEnd::Dropped, now, out);
            return;
        }
        if self.is_open(id) {
            out.push(HubAction::Emit {
                event: HubEvent::ForgetRefused { link: id },
            });
            return;
        }
        self.drop_link(id, now, out);
        out.push(HubAction::Emit {
            event: HubEvent::LinkForgotten { link: id },
        });
    }

    /// Closes link `id` for good and clears everything the hub kept for it. The index stays as a
    /// tombstone, so the ids of the other links do not move.
    fn drop_link(&mut self, id: LinkId, now: u64, out: &mut Vec<HubAction>) {
        self.close_link(id, now, out);
        if let Some(member) = self.links.get_mut(usize::from(id.0)) {
            drop(member.take());
        }
        self.grace.forget(id);
        self.clear_member_state(id, now);
    }

    /// Everything the hub kept about link `id` besides the link itself.
    fn clear_member_state(&mut self, id: LinkId, now: u64) {
        let i = usize::from(id.0);
        self.talk.release_owner(id.0, crate::time::MonoMs::new(now));
        if let Some(since) = self.released_since.get_mut(i) {
            *since = None;
        }
        if let Some(held) = self.held.get_mut(i) {
            *held = false;
        }
        if let Some(other) = self.other_parent.get_mut(i) {
            *other = None;
        }
        if let Some(other) = self.other_gate.get_mut(i) {
            *other = None;
        }
        if let Some(info) = self.manage_info.get_mut(i) {
            *info = None;
        }
    }

    /// `reopen_join`: the released links open for a rejoin window (a running hub only).
    fn reopen_join(&mut self, now: u64, out: &mut Vec<HubAction>) {
        if !self.running {
            return;
        }
        for step in self.grace.reopen_join(At(now)) {
            self.run_step(step, now, out);
        }
    }

    /// A rejoin a parent link asked for: ignored once [`MAX_PARENT_REJOINS`] windows were opened
    /// this session; a request that is ignored (window open, nothing released) does not count.
    fn parent_reopen_join(&mut self, now: u64, out: &mut Vec<HubAction>) {
        if !self.may_rejoin_for_parent(At(now)) {
            return;
        }
        self.parent_rejoins += 1;
        self.reopen_join(now, out);
    }

    fn may_rejoin_for_parent(&self, now: At) -> bool {
        let under_limit = self.parent_rejoins < MAX_PARENT_REJOINS;
        self.running && under_limit && self.grace.can_rejoin(now)
    }

    /// Lets go of link `id`: it closes without a stop notice and the platform hears why.
    fn release_link(
        &mut self,
        id: LinkId,
        reason: Option<ReleaseReason>,
        now: u64,
        out: &mut Vec<HubAction>,
    ) {
        if let Some(since) = self.released_since.get_mut(usize::from(id.0)) {
            since.get_or_insert(now);
        }
        self.close_link(id, now, out);
        out.push(HubAction::Emit {
            event: HubEvent::LinkReleased { link: id, reason },
        });
    }

    /// A seed for a link started again: one per restart of this run, so no two attempt ids repeat.
    fn next_restart_seed(&mut self) -> u64 {
        self.restarts += 1;
        self.entropy ^ self.restarts.wrapping_mul(0xD1B5_4A32_D192_ED03)
    }

    fn run_step(&mut self, step: Step, now: u64, out: &mut Vec<HubAction>) {
        match step {
            Step::Release(id) => self.release_link(id, None, now, out),
            Step::Refuse(id) => {
                self.release_link(id, Some(ReleaseReason::PlacesFull), now, out);
            }
            Step::Close(id) => self.close_link(id, now, out),
            Step::Reopen(id) | Step::Open(id) => {
                self.waves.remove(id.0);
                let seed = self.next_restart_seed();
                self.drive(id, now, LinkInput::Start { entropy: seed }, out);
                self.seed_missed(id, now);
                self.join_gate(id, out);
            }
        }
    }

    /// The hub's gate takes the samples the links handed over (a talk that ended restarts its
    /// hold time) and fans its outcome out to every running link; a new event is logged once.
    fn run_gate(&mut self, now: u64, out: &mut Vec<HubAction>) {
        let now = At(now);
        let Some(rms) = self.take_samples(now) else {
            return;
        };
        let outcomes: Vec<GateOutcome> =
            self.gates.iter_mut().map(|g| g.sample(now, rms)).collect();
        for (i, outcome) in outcomes.into_iter().enumerate() {
            let Ok(n) = u8::try_from(i) else { continue };
            self.log_gate_change(n, &outcome, now);
            self.apply_gate(LinkId(n), outcome, out);
        }
    }

    /// The sample the links handed over; a talk that ended restarts every gate's hold time.
    fn take_samples(&mut self, at: At) -> Option<f64> {
        let mut sample = None;
        let mut restart = false;
        for link in self.links.iter_mut().flatten() {
            restart |= link.take_gate_restart();
            sample = sample.or(link.take_gate_sample());
        }
        if restart {
            self.gates.iter_mut().for_each(|g| g.restart_hold(at));
        }
        sample
    }

    /// A link that starts takes the state of the gate, so it joins an open event.
    fn join_gate(&mut self, id: LinkId, out: &mut Vec<HubAction>) {
        let Some(state) = self.gates.get(usize::from(id.0)).map(LinkGate::state) else {
            return;
        };
        self.apply_gate(id, state, out);
    }

    fn apply_gate(&mut self, id: LinkId, outcome: GateOutcome, out: &mut Vec<HubAction>) {
        if self.is_tombstone(id) {
            return;
        }
        let now = self.link(id).map_or(0, Link::now_ms);
        let Some(actions) = self.run_link(id, |link| {
            link.is_active().then(|| link.apply_hub_gate(outcome))
        }) else {
            return;
        };
        for action in actions.into_iter().flatten() {
            self.route(id, now, action, out);
        }
    }

    /// The gate settings a link took (a valid `set_noise_gate`) are its own gate's; no link
    /// copies another's.
    fn follow_gate_settings(&mut self, input: &LinkInput) {
        if !matches!(input, LinkInput::SetNoiseGate { .. }) {
            return;
        }
        for (gate, link) in self.gates.iter_mut().zip(&self.links) {
            if let Some(link) = link.as_ref().filter(|l| l.is_active() && !l.is_tombstone()) {
                gate.set_params(link.gate_params());
            }
        }
    }

    /// A link that restarts after its release takes the events it missed (the platform asks for
    /// them in its first missed-events report, never as an alert).
    fn seed_missed(&mut self, id: LinkId, now: u64) {
        let Some(since) = self
            .released_since
            .get(usize::from(id.0))
            .copied()
            .flatten()
        else {
            return;
        };
        let missed = self.alerts.since(id.0, since, now);
        self.run_link(id, |link| {
            link.seed_missed(missed.since, &missed.events, missed.complete);
        });
    }

    /// Closes the attempt and the mailboxes of a link without a stop notice.
    fn close_link(&mut self, id: LinkId, now: u64, out: &mut Vec<HubAction>) {
        let Some(actions) = self.run_link(id, |link| link.release(now)) else {
            return;
        };
        for action in actions {
            self.route(id, now, action, out);
        }
    }

    /// One nonce per run for every link (the shared id of a noise event) and a seed of its own
    /// per link, so that no two links draw the same random bytes.
    fn start_links(&mut self, now: u64, entropy: u64, out: &mut Vec<HubAction>) {
        let nonce = hub_nonce(entropy);
        let mut order = Vec::new();
        for i in 0..self.links.len() {
            let Ok(n) = u8::try_from(i) else { continue };
            self.run_link(LinkId(n), |link| link.join_hub(nonce));
            // A link released before a restart stays closed until its probe or a rejoin opens it.
            if self.grace.is_parked(LinkId(n)) || self.link(LinkId(n)).is_none() {
                continue;
            }
            order.push(n);
        }
        let first = self.waves.begin(now, self.links.len(), order);
        for n in first {
            let seed = entropy ^ u64::from(n).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            self.drive(LinkId(n), now, LinkInput::Start { entropy: seed }, out);
        }
    }

    fn drive_all(&mut self, now: u64, input: &LinkInput, out: &mut Vec<HubAction>) {
        for i in 0..self.links.len() {
            if let Ok(i) = u8::try_from(i) {
                self.drive(LinkId(i), now, input.clone(), out);
            }
        }
        // The pending invite link takes the clock and the network, never audio or the gate.
        if !matches!(
            input,
            LinkInput::AudioLevel { .. } | LinkInput::AmbientFrames { .. }
        ) {
            self.drive_pending(now, input.clone(), out);
        }
    }

    /// Runs `f` on link `id` with the hub's talk arbiter lent to it.
    fn run_link<R>(&mut self, id: LinkId, f: impl FnOnce(&mut Link) -> R) -> Option<R> {
        let link = self.links.get_mut(usize::from(id.0))?.as_mut()?;
        link.swap_talk_arbiter(&mut self.talk, id.0);
        let result = f(link);
        link.swap_talk_arbiter(&mut self.talk, id.0);
        Some(result)
    }

    /// The places rule over the live trusted set, for the proven link `id`.
    fn places_full_for(&self, id: LinkId, now: u64) -> bool {
        let slots: Vec<SlotView> = self
            .links
            .iter()
            .enumerate()
            .map(|(i, l)| SlotView {
                trusted: l.as_ref().is_some_and(Link::peer_open),
                down_since: u8::try_from(i)
                    .ok()
                    .and_then(|n| self.grace.down_since(LinkId(n))),
            })
            .collect();
        places(&slots, id, now) == Decision::Refuse
    }

    fn drive(&mut self, id: LinkId, now: u64, input: LinkInput, out: &mut Vec<HubAction>) {
        if self.is_pending(id) {
            return self.drive_pending(now, input, out);
        }
        // A forgotten member is gone and a tombstone takes no audio or status: nothing reaches it.
        if self.link(id).is_none() || self.tombstone_ignores(id, &input) {
            return;
        }
        let full = self.places_full_for(id, now);
        let Some((actions, after)) = self.run_link(id, |link| {
            link.set_places_full(full);
            (
                link.handle(now, input),
                AfterDrive {
                    child: link.take_child_inbound(),
                    child_dropped: link.take_child_dropped(),
                    rejoin: link.take_rejoin_request(),
                    refused: link.take_refusal_over(),
                    own_gate: link.take_own_gate_change(),
                },
            )
        }) else {
            return;
        };
        for action in actions {
            self.route(id, now, action, out);
        }
        self.after_drive(id, now, after, out);
    }

    /// What the hub does with the requests a link left behind while it was driven.
    fn after_drive(&mut self, id: LinkId, now: u64, after: AfterDrive, out: &mut Vec<HubAction>) {
        self.child.dropped = self.child.dropped.saturating_add(after.child_dropped);
        if let Some(msg) = after.child {
            self.on_child_inbound(id, msg, now, out);
        }
        self.apply_own_gate(id, after.own_gate);
        if after.rejoin {
            self.parent_reopen_join(now, out);
        }
        if self.running {
            let asks = self
                .run_link(id, Link::take_manage_asks)
                .unwrap_or_default();
            self.on_manage_asks(id, &asks, now, out);
        }
        if after.refused && self.is_tombstone(id) {
            // Delivered: the removed device heard it; the tombstone and its secret go.
            self.end_tombstone(id, TombstoneEnd::Delivered, now, out);
        } else if after.refused && self.running {
            self.release_refused(id, now, out);
        }
    }

    /// Only this link's gate: a parent's request never touches another parent's.
    fn apply_own_gate(&mut self, id: LinkId, params: Option<GateParams>) {
        if let Some(params) = params
            && let Some(gate) = self.gates.get_mut(usize::from(id.0))
        {
            gate.set_params(params);
            self.mark_own_gate(id);
        }
    }

    /// The refusal of a proven parent ended: the link is released with its reason, never reopened
    /// by a probe or a rejoin window that is open already.
    fn release_refused(&mut self, id: LinkId, now: u64, out: &mut Vec<HubAction>) {
        if let Some(step) = self.grace.refuse(id) {
            self.run_step(step, now, out);
        }
    }

    /// One action of link `id` into the hub's: the microphone is per link, and a link's audio is
    /// kept closed while another link's probe tone runs.
    fn route(&mut self, id: LinkId, now: u64, action: LinkAction, out: &mut Vec<HubAction>) {
        match action {
            LinkAction::SetMicEnabled { enabled } => {
                if !enabled {
                    self.probe.owner_closed(id, now);
                }
                self.set_mic(id, now, enabled, out);
            }
            LinkAction::ProbeTone { .. } => {
                self.start_probe(id, now, out);
                out.push(HubAction::Link { link: id, action });
            }
            action => out.push(HubAction::Link { link: id, action }),
        }
    }

    fn set_mic(&mut self, id: LinkId, now: u64, enabled: bool, out: &mut Vec<HubAction>) {
        if enabled && self.probe.holds(id, now) {
            self.mark_held(id);
            return;
        }
        out.push(HubAction::SetMic { link: id, enabled });
    }

    fn mark_held(&mut self, id: LinkId) {
        if let Some(h) = self.held.get_mut(usize::from(id.0)) {
            *h = true;
        }
    }

    /// A test alert starts its tone: every other link that is open closes until the tone and its
    /// tail are over.
    fn start_probe(&mut self, id: LinkId, now: u64, out: &mut Vec<HubAction>) {
        self.probe.start(id, now);
        for i in 0..self.links.len() {
            let Ok(n) = u8::try_from(i) else { continue };
            let other = LinkId(n);
            let open = self.link(LinkId(n)).is_some_and(Link::mic_wanted);
            if other != id && open {
                self.mark_held(other);
                out.push(HubAction::SetMic {
                    link: other,
                    enabled: false,
                });
            }
        }
    }

    /// The probe window is over: the links it held open again by their own rules.
    fn end_probe(&mut self, now: u64, out: &mut Vec<HubAction>) {
        if !self.probe.take_end(now) {
            return;
        }
        for i in 0..self.links.len() {
            let Ok(n) = u8::try_from(i) else { continue };
            let held = self.held.get_mut(i).map(std::mem::take).unwrap_or(false);
            if held && self.link(LinkId(n)).is_some_and(Link::mic_wanted) {
                out.push(HubAction::SetMic {
                    link: LinkId(n),
                    enabled: true,
                });
            }
        }
    }

    fn reset_probe(&mut self) {
        self.probe.clear();
        self.held.fill(false);
    }

    /// The links other than `id` that have a trusted, open connection.
    fn open_others(&self, id: LinkId) -> Vec<LinkId> {
        (0..self.links.len())
            .filter_map(|i| u8::try_from(i).ok().map(LinkId))
            .filter(|l| *l != id && self.is_open(*l))
            .collect()
    }

    fn is_open(&self, id: LinkId) -> bool {
        self.link(id).is_some_and(Link::peer_open)
    }

    /// Sends `msg` to the parent of `id` (nothing if its connection is not open).
    fn send_to(&self, id: LinkId, msg: &DataMessage, out: &mut Vec<HubAction>) {
        let actions = (self.link(id)).map(|l| l.message_to_parent(msg));
        for action in actions.into_iter().flatten() {
            out.push(HubAction::Link { link: id, action });
        }
    }

    /// Tells each link's parent whether another parent device is connected, paired but away, or
    /// not there (one pairing only), when that changed. One rule over all members.
    fn sync_other_parent(&mut self, now: u64, out: &mut Vec<HubAction>) {
        for i in 0..self.links.len() {
            let Ok(n) = u8::try_from(i) else { continue };
            let id = LinkId(n);
            if self.is_tombstone(id) {
                continue;
            }
            let state = self.other_parent_state(id);
            // The relation is only for a connected other parent, and follows both gates.
            let gate = (state == OtherParent::Connected)
                .then(|| self.gate_relation_for(id))
                .flatten();
            if self.note_other_parent(i, state, gate) {
                self.drive(id, now, LinkInput::SetOtherParent { state, gate }, out);
            }
        }
    }

    fn other_parent_state(&self, id: LinkId) -> OtherParent {
        if self.link_count() < 2 {
            OtherParent::None
        } else if self.open_others(id).is_empty() {
            OtherParent::Absent
        } else {
            OtherParent::Connected
        }
    }

    /// Remembers what link `i` is told; whether that differs from what it was told before.
    fn note_other_parent(
        &mut self,
        i: usize,
        state: OtherParent,
        gate: Option<GateRelation>,
    ) -> bool {
        let same = self.other_parent.get(i).copied().flatten() == Some(state)
            && self.other_gate.get(i).copied().flatten() == gate;
        if let Some(slot) = self.other_parent.get_mut(i) {
            *slot = Some(state);
        }
        if let Some(slot) = self.other_gate.get_mut(i) {
            *slot = gate;
        }
        !same
    }

    /// Tells each link's parent whether its pairing manages and how many manage changes the run
    /// has made, when that changed. One rule over all members.
    fn sync_manage_info(&mut self, now: u64, out: &mut Vec<HubAction>) {
        for i in 0..self.links.len() {
            let Ok(n) = u8::try_from(i) else { continue };
            let id = LinkId(n);
            let Some(link) = self.live(id) else { continue };
            let info = (link.is_manager(), self.manage_changes);
            if self.manage_info.get(i).copied().flatten() != Some(info) {
                if let Some(slot) = self.manage_info.get_mut(i) {
                    *slot = Some(info);
                }
                let (manager, changes) = info;
                self.drive(id, now, LinkInput::SetManageInfo { manager, changes }, out);
            }
        }
    }

    /// Tells the platform when a resume bit changed, so it can persist them.
    fn emit_resume(&mut self, out: &mut Vec<HubAction>) {
        let links = self.grace.resume_bits();
        if self.last_resume.as_ref() != Some(&links) {
            self.last_resume = Some(links.clone());
            out.push(HubAction::Emit {
                event: HubEvent::Resume { links },
            });
        }
    }

    /// Tells the platform when the number of connected parents or a link's state changed.
    fn emit_status(&mut self, out: &mut Vec<HubAction>) {
        let links: Vec<HubLinkStatus> = self
            .links
            .iter()
            .enumerate()
            .filter_map(|(i, l)| l.as_ref().map(|l| (i, l)))
            .filter(|(_, l)| !l.is_tombstone())
            .map(|(i, l)| HubLinkStatus {
                link: LinkId(u8::try_from(i).unwrap_or(u8::MAX)),
                state: if self
                    .grace
                    .is_released(LinkId(u8::try_from(i).unwrap_or(u8::MAX)))
                {
                    HubLinkState::Released
                } else {
                    link_state(l)
                },
                manager: l.is_manager(),
            })
            .collect();
        let connected = links
            .iter()
            .filter(|l| l.state == HubLinkState::Connected)
            .count();
        let status = HubStatus {
            connected: u8::try_from(connected).unwrap_or(u8::MAX),
            total: u8::try_from(links.len()).unwrap_or(u8::MAX),
            links,
        };
        if self.last_status.as_ref() != Some(&status) {
            self.last_status = Some(status.clone());
            out.push(HubAction::Emit {
                event: HubEvent::Status { status },
            });
        }
    }
}

/// A link that is not connected and met a device without its pin needs the pairing again.
fn link_state(link: &Link) -> HubLinkState {
    let mut state = link.status().map(|s| s.state);
    // A verified attempt whose parent is not proven yet holds no place and is not connected.
    if state == Some(LinkState::Connected) && !link.peer_open() {
        state = Some(LinkState::Connecting);
    }
    if link.pin_mismatch() && state != Some(LinkState::Connected) {
        return HubLinkState::NeedsPairAgain;
    }
    state_of(state)
}

fn state_of(state: Option<LinkState>) -> HubLinkState {
    match state {
        None | Some(LinkState::Stopped) => HubLinkState::Stopped,
        Some(LinkState::Connecting) => HubLinkState::Waiting,
        Some(LinkState::Connected) => HubLinkState::Connected,
        Some(LinkState::Reconnecting) => HubLinkState::Recovering,
        Some(LinkState::PeerStopped) => HubLinkState::PeerStopped,
        Some(LinkState::FailedNeedsUser) => HubLinkState::Failed,
    }
}
