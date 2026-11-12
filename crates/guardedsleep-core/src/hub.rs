//! `BabyHub`: one baby unit with up to two saved parent pairings (`multi-parent-pairings`). It
//! owns one baby [`Link`] per pairing and every rule between them, so no cross-link safety logic
//! lives in a platform: the join window, the grace period, the "last parent is never dropped" rule,
//! released links with their probe openings, the rate-limited rejoin, the resume flags, the one
//! noise gate with per-run event ids, the microphone per link (a test alert closes every other
//! link), the forwarding of a noise acknowledgment for the current event, the `other_parent`
//! status of each recipient and, through [`Link`]'s talk-back, the one talker.
//!
//! Sans-IO like the rest of the core: the platform feeds [`HubInput`]s with a monotonic
//! millisecond clock (call `Tick` at least every 500 ms while monitoring) and executes the
//! [`HubAction`]s. Mailbox ids and attempt handles are link-local, so every [`LinkAction`] comes
//! tagged with the [`LinkId`] it belongs to, and so does every input that carries such an id. The
//! platform never starts, stops or prioritises a link on its own.
//!
//! A hub with one link behaves exactly like that baby `Link` (plus event ids and the status
//! words of the hub): nothing is ever released, because every rule that releases a link needs a
//! second trusted one.
//!
//! How the shared parts work: the baby-side state that belongs to the room (noise gate, talk
//! arbitration, status of the phone) is one [`BabyShared`] owned by the hub. For the duration of
//! one call the hub swaps it into the link it drives, so the `Link` code stays what it is for a
//! single link and a hub link can never see a second gate.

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

use crate::link::{BabyShared, HubSignal, Link, LinkAction, LinkConfig, LinkInput, LinkStatus};
use crate::noise::NoiseGate;
use crate::protocol::{DeviceStatus, OtherParent, Role};
use crate::session::ConfigError;
use crate::talk::TalkLevel;

/// A parent link of the hub: its position in `HubConfig::links`.
pub type LinkId = u8;

/// A baby unit holds at most this many parent pairings (owner decision, 2026-11-11).
pub const MAX_PARENT_LINKS: usize = 2;
/// Every saved pairing waits for its parent this long after the start, and after the first parent
/// became trusted, whichever is later.
pub const JOIN_WINDOW_MS: u64 = 120_000;
/// A trusted parent link that goes down while another one is trusted recovers this long, then is
/// released.
pub const PARENT_GRACE_MS: u64 = 300_000;
/// A released link opens its mailboxes this long ...
pub const RELEASED_PROBE_OPEN_MS: u64 = 60_000;
/// ... every this long, so its parent can come back alone.
pub const RELEASED_PROBE_EVERY_MS: u64 = 600_000;
/// `reopen_join` opens every released link for this long.
pub const REJOIN_OPEN_MS: u64 = 120_000;
/// `reopen_join` is honoured at most this often (and not at all without a released link).
pub const REJOIN_MIN_INTERVAL_MS: u64 = 10_000;
/// A release that falls due while an attempt is being negotiated waits for it, at most this long.
const RELEASE_DEFER_MS: u64 = 30_000;

/// The hub's inputs. Link-local ids (mailbox, attempt) only travel inside [`HubInput::Link`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HubInput {
    /// Starts monitoring: every link starts, and the join window opens.
    Start {
        entropy: u64,
    },
    /// Stops monitoring on purpose: every link announces it and closes.
    Stop,
    Tick,
    WallClock {
        unix_s: u64,
    },
    NetworkAvailable,
    /// The shared microphone's level, ~10 Hz. One noise gate serves every link.
    AudioLevel {
        rms: f64,
    },
    /// The phone state (and the answer to `apply_quiet`, which is the same input here).
    DeviceStatus {
        status: DeviceStatus,
    },
    QuietApplied {
        state: DeviceStatus,
    },
    SetNoiseGate {
        threshold: f64,
        hold_ms: u64,
    },
    /// The talk-back switch of one saved pairing (local to the baby; no message sets it). Accepted
    /// before `start` too and kept across `stop`.
    SetTalkBack {
        link: LinkId,
        enabled: bool,
        level: TalkLevel,
        chime: bool,
    },
    SetTalkMuted {
        muted: bool,
    },
    SetRawCapture {
        raw: bool,
    },
    TalkSettingsOpened,
    TalkLevel {
        rms: f64,
    },
    /// An adult on the unlocked baby unit asks the released parent links to come back.
    ReopenJoin,
    /// An input of one parent link: mailbox events, attempt events, `talk_chime_done`,
    /// `talk_rtp_outside_grant`. Hub-wide inputs sent this way are ignored.
    Link {
        link: LinkId,
        input: LinkInput,
    },
}

impl HubInput {
    /// The hub input for a link input of `link`'s platform: hub-wide inputs become their hub
    /// form, the rest travels as [`HubInput::Link`] (which the hub ignores unless it is
    /// link-local). For a host that drives a hub through per-link input streams.
    pub fn from_link(link: LinkId, input: LinkInput) -> Self {
        match input {
            LinkInput::Start { entropy } => Self::Start { entropy },
            LinkInput::Stop => Self::Stop,
            LinkInput::Tick => Self::Tick,
            LinkInput::WallClock { unix_s } => Self::WallClock { unix_s },
            LinkInput::NetworkAvailable => Self::NetworkAvailable,
            LinkInput::AudioLevel { rms } => Self::AudioLevel { rms },
            LinkInput::TalkLevel { rms } => Self::TalkLevel { rms },
            LinkInput::DeviceStatus { status } => Self::DeviceStatus { status },
            LinkInput::QuietApplied { state } => Self::QuietApplied { state },
            LinkInput::SetNoiseGate { threshold, hold_ms } => {
                Self::SetNoiseGate { threshold, hold_ms }
            }
            LinkInput::SetTalkBack {
                enabled,
                level,
                chime,
            } => Self::SetTalkBack {
                link,
                enabled,
                level,
                chime,
            },
            LinkInput::SetTalkMuted { muted } => Self::SetTalkMuted { muted },
            LinkInput::SetRawCapture { raw } => Self::SetRawCapture { raw },
            LinkInput::TalkSettingsOpened => Self::TalkSettingsOpened,
            other => Self::Link { link, input: other },
        }
    }
}

/// The hub's actions: the link actions with their link, the microphone per link, hub events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HubAction {
    /// An action of one parent link. Mailbox ids and attempt handles are local to that link; the
    /// talk playback actions (`play_talk_chime`, `set_talk_playback`) name the link beside the
    /// attempt, and only the talking link's talk receiver is ever enabled.
    Link {
        link: LinkId,
        action: LinkAction,
    },
    /// Open or close the audio of one link (replaces `set_mic_enabled`). One microphone serves
    /// every link; the platform keeps it open while any link is enabled.
    /// Every new attempt's audio track starts disabled: the hub emits `SetMic { false }` of the
    /// link right after each `CreateAttempt`, and the track is enabled only by a `SetMic { true }`
    /// issued after that creation. A test alert's `SetMic { false }` of the other links precedes
    /// its `SendProbeTone`.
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
    /// The hub released a link (no stop notice was sent).
    LinkReleased { link: LinkId, reason: ReleaseReason },
    /// The non-secret resume flag of a link changed: persist it next to the pairing and pass it
    /// as `HubConfig::resume` after a process death. Cleared on a deliberate stop.
    TrustedChanged { link: LinkId, trusted: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum ReleaseReason {
    /// The join window closed and this parent never connected in this run.
    JoinWindow,
    /// The parent was down for the whole grace period while another parent was connected.
    Grace,
    /// The parent stopped monitoring on purpose while another parent was connected.
    PeerStopped,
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
    /// Released: mailboxes closed except for the probe openings.
    Released,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct HubLinkStatus {
    pub link: LinkId,
    pub state: HubLinkState,
    /// This pairing's parent could not be pinned or recognised and needs a new invite from this
    /// device (the link's sticky `pair_again` cause). Independent of the other link: it stays set
    /// while the other parent is connected, and clears once this link is trusted.
    pub needs_pair_again: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct HubStatus {
    /// Parent devices connected right now (trusted links).
    pub connected: u8,
    /// Saved parent pairings of this hub.
    pub total: u8,
    pub links: Vec<HubLinkStatus>,
}

/// The hub's configuration: one baby [`LinkConfig`] per saved parent pairing (1 to 2, distinct
/// PSKs, each with its own seed). The noise gate of the hub starts with the first link's settings.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct HubConfig {
    pub links: Vec<LinkConfig>,
    /// Per link, in order: its parent was trusted in a session that was cut off (process death),
    /// from the last `TrustedChanged`. Such links start in the grace period instead of a new join
    /// window. Empty means none. Never a secret.
    #[serde(default)]
    pub resume: Vec<bool>,
}

// LinkConfig redacts its secrets in `Debug`; the hub config only adds flags.
impl std::fmt::Debug for HubConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HubConfig")
            .field("links", &self.links)
            .field("resume", &self.resume)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    /// Waiting for a parent that has not been trusted yet in this run.
    Joining,
    Joined,
    /// Was trusted (or resumed); down now, retrying. `grace_from` counts only while another link
    /// is trusted.
    Down {
        grace_from: u64,
    },
    Released,
}

struct Member {
    link: Link,
    phase: Phase,
    /// Cached `Link::hub_trusted`, for edge detection.
    trusted: bool,
    /// The resume flag as last reported.
    flag: bool,
    resume: bool,
    /// Released: when the next probe opening starts.
    next_probe_at: u64,
}

/// The join window of the current "epoch": the start of monitoring, or the moment the last parent
/// was lost. It closes at `max(epoch_start, first_trusted) + JOIN_WINDOW_MS`, and not before a
/// parent is trusted (nobody connects: every link keeps waiting).
struct Window {
    epoch_start: u64,
    first_trusted: Option<u64>,
}

/// What a flush of the statuses depends on besides the hub's own fields.
#[derive(PartialEq)]
struct SharedSig {
    talking: Option<u8>,
    paused: bool,
    blocked: bool,
    mic_silent: bool,
    platform: DeviceStatus,
    threshold: u64,
    hold: u64,
    muted: bool,
    unconfirmed: bool,
}

pub struct BabyHub {
    members: Vec<Member>,
    shared: BabyShared,
    running: bool,
    now: u64,
    window: Option<Window>,
    last_rejoin: Option<u64>,
    last_status: Option<HubStatus>,
    sig: Option<SharedSig>,
    /// The gate settings the hub restores at every start (the first link's).
    gate: (f64, u64),
}

type Out = Vec<HubAction>;

impl BabyHub {
    pub fn new(cfg: HubConfig) -> Result<Self, ConfigError> {
        let n = cfg.links.len();
        if n == 0
            || n > MAX_PARENT_LINKS
            || !(cfg.resume.is_empty() || cfg.resume.len() == n)
            || cfg.links.iter().any(|l| l.role != Role::Baby)
        {
            return Err(ConfigError::InvalidHub);
        }
        let gate = cfg
            .links
            .first()
            .map(|l| (l.noise_threshold, l.noise_hold_ms))
            .ok_or(ConfigError::InvalidHub)?;
        let mut members = Vec::with_capacity(n);
        for (i, lc) in cfg.links.into_iter().enumerate() {
            let mut link = Link::new(lc)?;
            let idx = u8::try_from(i).map_err(|_| ConfigError::InvalidHub)?;
            link.join_hub(idx);
            // Two links with one room would be one pairing twice.
            if members
                .iter()
                .any(|m: &Member| m.link.room_id() == link.room_id())
            {
                return Err(ConfigError::InvalidHub);
            }
            members.push(Member {
                link,
                phase: Phase::Joining,
                trusted: false,
                flag: false,
                resume: cfg.resume.get(i).copied().unwrap_or(false),
                next_probe_at: 0,
            });
        }
        Ok(Self {
            members,
            shared: BabyShared::new(gate.0, gate.1),
            running: false,
            now: 0,
            window: None,
            last_rejoin: None,
            last_status: None,
            sig: None,
            gate,
        })
    }

    /// Whether monitoring is on (between `start` and `stop`).
    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn link_count(&self) -> usize {
        self.members.len()
    }

    /// The PSK-derived room id of one link.
    pub fn room_id(&self, link: LinkId) -> Option<&str> {
        self.members
            .get(usize::from(link))
            .map(|m| m.link.room_id())
    }

    /// The last status of one link (for tests and diagnostics; a released link reports no
    /// escalation, the hub status carries its state).
    pub fn link_status(&self, link: LinkId) -> Option<&LinkStatus> {
        self.members
            .get(usize::from(link))
            .and_then(|m| m.link.status())
    }

    pub fn status(&self) -> Option<&HubStatus> {
        self.last_status.as_ref()
    }

    /// Whether the parent of `link` is trusted right now.
    pub fn is_trusted(&self, link: LinkId) -> bool {
        self.members
            .get(usize::from(link))
            .is_some_and(|m| m.trusted)
    }

    /// Whether `link` is released (closed except for its probe openings).
    pub fn is_released(&self, link: LinkId) -> bool {
        self.members
            .get(usize::from(link))
            .is_some_and(|m| m.phase == Phase::Released)
    }

    /// The live attempt handle of one link (tests and diagnostics).
    pub fn live_attempt(&self, link: LinkId) -> Option<u32> {
        self.members
            .get(usize::from(link))
            .and_then(|m| m.link.live_attempt())
    }

    pub fn handle(&mut self, now_ms: u64, input: HubInput) -> Vec<HubAction> {
        let now = now_ms.max(self.now);
        self.now = now;
        let mut out = Out::new();
        // The link whose handler already pumped this call: the others are pumped in `settle`.
        let mut driven: Option<usize> = None;
        let mut all_driven = false;
        let input = match shared_link_input(input) {
            Ok(shared) => {
                let driven = self.shared_input(now, shared, &mut out);
                if self.running {
                    self.settle(now, driven, false, &mut out);
                }
                return out;
            }
            Err(input) => input,
        };
        match input {
            HubInput::Start { entropy } => {
                self.start(now, entropy, &mut out);
                all_driven = true;
            }
            HubInput::Stop => {
                self.stop(now, &mut out);
                return out;
            }
            HubInput::Tick => {
                self.drive_all(now, &LinkInput::Tick, &mut out);
                all_driven = true;
            }
            HubInput::WallClock { unix_s } => {
                self.drive_all(now, &LinkInput::WallClock { unix_s }, &mut out);
                all_driven = true;
            }
            HubInput::NetworkAvailable => {
                self.drive_all(now, &LinkInput::NetworkAvailable, &mut out);
                all_driven = true;
            }
            HubInput::AudioLevel { rms } => driven = self.audio_level(now, rms, &mut out),
            HubInput::SetTalkBack {
                link,
                enabled,
                level,
                chime,
            } => {
                let i = usize::from(link);
                if i < self.members.len() {
                    self.drive(
                        i,
                        now,
                        LinkInput::SetTalkBack {
                            enabled,
                            level,
                            chime,
                        },
                        &mut out,
                    );
                    driven = Some(i);
                }
            }
            HubInput::ReopenJoin => {
                if self.running {
                    self.rejoin(now);
                }
            }
            HubInput::Link { link, input } => {
                let i = usize::from(link);
                if i < self.members.len() && link_local(&input) {
                    self.drive(i, now, input, &mut out);
                    driven = Some(i);
                }
            }
            // The shared inputs returned above.
            _ => {}
        }
        if self.running {
            self.settle(now, driven, all_driven, &mut out);
        }
        out
    }

    // ---- driving the links -----------------------------------------------------------------

    /// Runs `f` on link `i` with the shared state swapped in, and appends what it produced.
    fn with_link(
        &mut self,
        i: usize,
        out: &mut Out,
        f: impl FnOnce(&mut Link, &mut Vec<LinkAction>),
    ) {
        let Self {
            members, shared, ..
        } = self;
        let Some(m) = members.get_mut(i) else {
            return;
        };
        let mut acts = Vec::new();
        m.link.swap_shared(shared);
        f(&mut m.link, &mut acts);
        m.link.swap_shared(shared);
        if acts
            .iter()
            .any(|a| matches!(a, LinkAction::SendProbeTone { .. }))
        {
            // A test alert closes every other link's audio before its tone is sent.
            for j in (0..self.members.len()).filter(|j| *j != i) {
                self.exclude_mic(j, out);
            }
        }
        push_actions(i, acts, out);
    }

    /// Closes link `j`'s audio for another link's test alert (not generic: `with_link` calls it).
    fn exclude_mic(&mut self, j: usize, out: &mut Out) {
        let now = self.now;
        let Self {
            members, shared, ..
        } = self;
        let Some(m) = members.get_mut(j) else {
            return;
        };
        let mut acts = Vec::new();
        m.link.swap_shared(shared);
        m.link.hub_exclude_mic(now, &mut acts);
        m.link.swap_shared(shared);
        push_actions(j, acts, out);
    }

    fn drive(&mut self, i: usize, now: u64, input: LinkInput, out: &mut Out) {
        self.with_link(i, out, |l, acts| acts.extend(l.handle(now, input)));
    }

    fn drive_all(&mut self, now: u64, input: &LinkInput, out: &mut Out) {
        for i in 0..self.members.len() {
            self.drive(i, now, input.clone(), out);
        }
    }

    /// The link that carries hub-wide inputs: the first that runs, otherwise the first.
    fn driver(&self) -> usize {
        self.members
            .iter()
            .position(|m| m.link.is_running())
            .unwrap_or(0)
    }

    fn shared_input(&mut self, now: u64, input: LinkInput, out: &mut Out) -> Option<usize> {
        let i = self.driver();
        self.drive(i, now, input, out);
        Some(i)
    }

    fn audio_level(&mut self, now: u64, rms: f64, out: &mut Out) -> Option<usize> {
        if !self.running {
            return None;
        }
        // Every link's outage learns of the sample before it is stored.
        for i in 0..self.members.len() {
            self.with_link(i, out, |l, _| l.note_audio_gap(now));
        }
        let d = self.driver();
        let before = self.shared.event_seq;
        self.drive(d, now, LinkInput::AudioLevel { rms }, out);
        if self.shared.event_seq != before
            && let Some((event, rms)) = self.shared.last_loud
        {
            // One event, one id, every parent link.
            for j in (0..self.members.len()).filter(|j| *j != d) {
                self.with_link(j, out, |l, acts| {
                    l.on_gate_loud(now, rms, Some(event), acts)
                });
            }
        }
        Some(d)
    }

    // ---- lifecycle -------------------------------------------------------------------------

    fn start(&mut self, now: u64, entropy: u64, out: &mut Out) {
        if self.running {
            return;
        }
        self.running = true;
        for m in &mut self.members {
            m.trusted = false;
            m.flag = m.resume;
            // A link that was not connected before the interruption waits like a new one (no
            // release before a parent is trusted again: the last-parent rule needs it listening).
            m.phase = if m.resume {
                Phase::Down { grace_from: now }
            } else {
                Phase::Joining
            };
            m.next_probe_at = now;
        }
        self.window = Some(Window {
            epoch_start: now,
            first_trusted: None,
        });
        self.last_rejoin = None;
        self.last_status = None;
        for i in 0..self.members.len() {
            // Each link carries its own entropy: attempt ids differ between links.
            let e = entropy.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            self.drive(i, now, LinkInput::Start { entropy: e }, out);
        }
        // Every link start rebuilt the shared state from its own config; the hub's gate is the
        // first link's.
        self.shared.gate = NoiseGate::new(self.gate.0, self.gate.1);
        self.sig = None;
    }

    fn stop(&mut self, now: u64, out: &mut Out) {
        if !self.running {
            return;
        }
        for i in 0..self.members.len() {
            self.drive(i, now, LinkInput::Stop, out);
        }
        self.running = false;
        self.window = None;
        for i in 0..self.members.len() {
            let flag = self.members.get(i).is_some_and(|m| m.flag);
            if let Some(m) = self.members.get_mut(i) {
                m.trusted = false;
                m.flag = false;
                m.phase = Phase::Joining;
            }
            if flag {
                out.push(trusted_changed(i, false));
            }
        }
        self.emit_status(out);
    }

    // ---- the rules -------------------------------------------------------------------------

    fn any_other_trusted(&self, i: usize) -> bool {
        self.members
            .iter()
            .enumerate()
            .any(|(j, m)| j != i && m.trusted)
    }

    fn any_trusted(&self) -> bool {
        self.members.iter().any(|m| m.trusted)
    }

    /// After every input: let the links settle, apply the rules, publish the status.
    fn settle(&mut self, now: u64, driven: Option<usize>, all_driven: bool, out: &mut Out) {
        self.process_signals(now, out);
        if !all_driven {
            // A shared change (gate, talk, phone status) must reach the other links' timers and
            // microphones; a pump is idempotent.
            for i in (0..self.members.len()).filter(|i| Some(*i) != driven) {
                self.drive(i, now, LinkInput::Tick, out);
            }
        }
        for _ in 0..3 {
            if !self.evaluate(now, out) {
                break;
            }
            // A rule opened or closed a link: let it act on it right away.
            for i in 0..self.members.len() {
                self.drive(i, now, LinkInput::Tick, out);
            }
            self.process_signals(now, out);
        }
        self.sync_links(now, out);
        self.emit_status(out);
    }

    fn process_signals(&mut self, now: u64, out: &mut Out) {
        for i in 0..self.members.len() {
            let signals = self
                .members
                .get_mut(i)
                .map(|m| m.link.take_signals())
                .unwrap_or_default();
            // Only a trusted parent may ask the hub for anything.
            let trusted = self.members.get(i).is_some_and(|m| m.link.hub_trusted());
            for s in signals.into_iter().filter(|_| trusted) {
                match s {
                    HubSignal::ReopenJoin => self.rejoin(now),
                    HubSignal::NoiseAck { event } => {
                        // Only the current event: an earlier id is stale and changes nothing.
                        if event != 0 && event == self.shared.event_seq {
                            for j in 0..self.members.len() {
                                let trusted =
                                    j != i && self.members.get(j).is_some_and(|m| m.trusted);
                                if trusted {
                                    self.with_link(j, out, |l, acts| {
                                        l.hub_noise_acked_elsewhere(event, acts)
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// A release or window end that is due waits for a handshake in progress, at most
    /// [`RELEASE_DEFER_MS`].
    fn release_deferred(&self, i: usize, due: u64, now: u64) -> bool {
        self.members
            .get(i)
            .is_some_and(|m| m.link.has_live_attempt())
            && now < due.saturating_add(RELEASE_DEFER_MS)
    }

    /// Opens every released link for [`REJOIN_OPEN_MS`]; at most once per
    /// [`REJOIN_MIN_INTERVAL_MS`], and not at all when nothing is released.
    fn rejoin(&mut self, now: u64) {
        if self
            .last_rejoin
            .is_some_and(|t| now.saturating_sub(t) < REJOIN_MIN_INTERVAL_MS)
        {
            return;
        }
        let mut any = false;
        for m in &mut self.members {
            if m.phase == Phase::Released {
                m.link.open_window(now, now.saturating_add(REJOIN_OPEN_MS));
                any = true;
            }
        }
        if any {
            self.last_rejoin = Some(now);
        }
    }

    /// Trust edges, then the timers. Returns whether a link was opened, closed or released, so the
    /// caller pumps the links again.
    fn evaluate(&mut self, now: u64, out: &mut Out) -> bool {
        let mut changed = false;
        for i in 0..self.members.len() {
            let t = self.members.get(i).is_some_and(|m| m.link.hub_trusted());
            let was = self.members.get(i).is_some_and(|m| m.trusted);
            if t == was {
                continue;
            }
            if let Some(m) = self.members.get_mut(i) {
                m.trusted = t;
            }
            changed = true;
            if t {
                self.became_trusted(i, now, out);
            } else {
                self.lost_trust(i, now, out);
            }
        }
        changed |= self.reopen_released_when_alone(now);
        changed |= self.close_join_window(now, out);
        changed |= self.expire_grace(now, out);
        changed |= self.run_openings(now, out);
        changed
    }

    fn became_trusted(&mut self, i: usize, now: u64, out: &mut Out) {
        let others = self.any_other_trusted(i);
        if let Some(m) = self.members.get_mut(i) {
            m.link.unrelease(now);
            m.phase = Phase::Joined;
            if !m.flag {
                m.flag = true;
                out.push(trusted_changed(i, true));
            }
        }
        if !others {
            // The first parent of an epoch: its window runs from now, and the links that went
            // down meanwhile get their grace period counted from here.
            match self.window.as_mut() {
                Some(w) if w.first_trusted.is_none() => w.first_trusted = Some(now),
                Some(_) => {}
                None => {
                    self.window = Some(Window {
                        epoch_start: now,
                        first_trusted: Some(now),
                    })
                }
            }
            for m in &mut self.members {
                if let Phase::Down { .. } = m.phase {
                    m.phase = Phase::Down { grace_from: now };
                }
            }
        }
    }

    fn lost_trust(&mut self, i: usize, now: u64, out: &mut Out) {
        let others = self.any_other_trusted(i);
        let deliberate = self
            .members
            .get(i)
            .is_some_and(|m| m.link.peer_stopped_now());
        if others && deliberate {
            // The parent said goodbye while another parent is connected: the link does not wait in
            // `peer_stopped`, it is released at once (without a stop notice of ours).
            self.release(i, now, ReleaseReason::PeerStopped, out);
            return;
        }
        if let Some(m) = self.members.get_mut(i) {
            m.phase = Phase::Down { grace_from: now };
        }
        if !others {
            // Nobody is connected any more: nothing is released, the released links reopen, and
            // the next trusted parent starts a new join window.
            self.window = Some(Window {
                epoch_start: now,
                first_trusted: None,
            });
        }
    }

    /// The last-parent rule, whenever nobody is trusted (after losing the last parent as well as
    /// after a resume): nothing stays released, every link waits for its parent again and the next
    /// trusted parent starts a new join window. Returns whether a link was taken back.
    fn reopen_released_when_alone(&mut self, now: u64) -> bool {
        if self.any_trusted() {
            return false;
        }
        let mut changed = false;
        for m in &mut self.members {
            if m.phase == Phase::Released {
                m.link.unrelease(now);
                m.phase = Phase::Joining;
                changed = true;
            }
        }
        changed
    }

    fn release(&mut self, i: usize, now: u64, reason: ReleaseReason, out: &mut Out) {
        self.with_link(i, out, |l, acts| l.release_into(now, acts));
        let mut reported = false;
        if let Some(m) = self.members.get_mut(i) {
            m.phase = Phase::Released;
            m.next_probe_at = now.saturating_add(RELEASED_PROBE_EVERY_MS);
            if m.flag {
                m.flag = false;
                reported = true;
            }
        }
        if reported {
            out.push(trusted_changed(i, false));
        }
        out.push(HubAction::Emit {
            event: HubEvent::LinkReleased {
                link: link_id(i),
                reason,
            },
        });
    }

    /// At the end of the join window every link that never joined is released. Not while nobody
    /// is trusted, and a link in the middle of a handshake gets a moment to finish.
    fn close_join_window(&mut self, now: u64, out: &mut Out) -> bool {
        let Some(w) = self.window.as_ref() else {
            return false;
        };
        let Some(first) = w.first_trusted else {
            return false;
        };
        let due = w.epoch_start.max(first).saturating_add(JOIN_WINDOW_MS);
        if now < due || !self.any_trusted() {
            return false;
        }
        let mut done = true;
        let mut changed = false;
        for i in 0..self.members.len() {
            let Some(m) = self.members.get(i) else {
                continue;
            };
            if m.phase != Phase::Joining {
                continue;
            }
            if self.release_deferred(i, due, now) {
                done = false;
                continue;
            }
            self.release(i, now, ReleaseReason::JoinWindow, out);
            changed = true;
        }
        if done {
            self.window = None;
        }
        changed
    }

    /// A link that was trusted and stayed down for the grace period while another parent is
    /// connected is released.
    fn expire_grace(&mut self, now: u64, out: &mut Out) -> bool {
        let mut changed = false;
        for i in 0..self.members.len() {
            let Some(m) = self.members.get(i) else {
                continue;
            };
            let Phase::Down { grace_from } = m.phase else {
                continue;
            };
            let due = grace_from.saturating_add(PARENT_GRACE_MS);
            if now < due || !self.any_other_trusted(i) {
                continue;
            }
            if self.release_deferred(i, due, now) {
                continue;
            }
            self.release(i, now, ReleaseReason::Grace, out);
            changed = true;
        }
        changed
    }

    /// The probe openings and rejoin windows of the released links.
    fn run_openings(&mut self, now: u64, out: &mut Out) -> bool {
        let mut changed = false;
        for i in 0..self.members.len() {
            let Some(m) = self.members.get(i) else {
                continue;
            };
            if m.phase != Phase::Released {
                continue;
            }
            match m.link.opening_until() {
                Some(until) if now >= until => {
                    if self.release_deferred(i, until, now) {
                        continue;
                    }
                    self.with_link(i, out, |l, acts| l.end_window(acts));
                    changed = true;
                }
                None if now >= m.next_probe_at => {
                    if let Some(m) = self.members.get_mut(i) {
                        m.link
                            .open_window(now, now.saturating_add(RELEASED_PROBE_OPEN_MS));
                        m.next_probe_at = now.saturating_add(RELEASED_PROBE_EVERY_MS);
                    }
                    changed = true;
                }
                _ => {}
            }
        }
        changed
    }

    /// The per-link views: what each status says about the other parent device, and whose audio a
    /// running test alert closes. Statuses are re-sent when a shared fact changed.
    fn sync_links(&mut self, now: u64, out: &mut Out) {
        let sig = self.signature();
        let force = self.sig.as_ref() != Some(&sig);
        self.sig = Some(sig);
        let n = self.members.len();
        let prober = self
            .members
            .iter()
            .position(|m| m.link.probe_tone_active(now));
        for i in 0..n {
            let other_parent = (n == MAX_PARENT_LINKS).then(|| {
                if self.any_other_trusted(i) {
                    OtherParent::Connected
                } else {
                    OtherParent::Absent
                }
            });
            let excluded = prober.is_some_and(|p| p != i);
            self.with_link(i, out, |l, acts| {
                l.hub_sync(now, other_parent, excluded, force, acts)
            });
        }
    }

    fn signature(&self) -> SharedSig {
        let t = &self.shared.talk;
        SharedSig {
            talking: t.talking_link(),
            paused: t.paused(),
            blocked: t.blocked_shown(),
            mic_silent: self.shared.mic_silent,
            platform: self.shared.platform_status.clone(),
            threshold: self.shared.gate.threshold().to_bits(),
            hold: self.shared.gate.hold_ms(),
            muted: t.muted(),
            unconfirmed: t.warns_unconfirmed(),
        }
    }

    fn emit_status(&mut self, out: &mut Out) {
        let links: Vec<HubLinkStatus> = self
            .members
            .iter()
            .enumerate()
            .map(|(i, m)| HubLinkStatus {
                link: link_id(i),
                needs_pair_again: self.running && m.link.needs_pair_again(),
                state: if !self.running {
                    HubLinkState::Stopped
                } else {
                    match m.phase {
                        Phase::Released => HubLinkState::Released,
                        Phase::Joined => HubLinkState::Connected,
                        Phase::Joining => HubLinkState::Waiting,
                        Phase::Down { .. } if m.link.peer_stopped_now() => {
                            HubLinkState::PeerStopped
                        }
                        Phase::Down { .. } => HubLinkState::Recovering,
                    }
                },
            })
            .collect();
        let connected =
            u8::try_from(self.members.iter().filter(|m| m.trusted).count()).unwrap_or(u8::MAX);
        let status = HubStatus {
            connected,
            total: u8::try_from(self.members.len()).unwrap_or(u8::MAX),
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

fn link_id(i: usize) -> LinkId {
    u8::try_from(i).unwrap_or(u8::MAX)
}

fn trusted_changed(i: usize, trusted: bool) -> HubAction {
    HubAction::Emit {
        event: HubEvent::TrustedChanged {
            link: link_id(i),
            trusted,
        },
    }
}

/// The link actions with their link; the microphone becomes `SetMic` of that link.
fn push_actions(i: usize, acts: Vec<LinkAction>, out: &mut Out) {
    let link = link_id(i);
    for action in acts {
        match action {
            LinkAction::SetMicEnabled { enabled } => out.push(HubAction::SetMic { link, enabled }),
            action => {
                let created = matches!(action, LinkAction::CreateAttempt { .. });
                out.push(HubAction::Link { link, action });
                if created {
                    // A new attempt's audio track starts disabled; only a `SetMic` issued after
                    // its creation enables it.
                    out.push(HubAction::SetMic {
                        link,
                        enabled: false,
                    });
                }
            }
        }
    }
}

/// The hub-wide inputs that are the same link input on the driving link.
fn shared_link_input(input: HubInput) -> Result<LinkInput, HubInput> {
    Ok(match input {
        HubInput::DeviceStatus { status } => LinkInput::DeviceStatus { status },
        HubInput::QuietApplied { state } => LinkInput::QuietApplied { state },
        HubInput::SetNoiseGate { threshold, hold_ms } => {
            LinkInput::SetNoiseGate { threshold, hold_ms }
        }
        HubInput::SetTalkMuted { muted } => LinkInput::SetTalkMuted { muted },
        HubInput::SetRawCapture { raw } => LinkInput::SetRawCapture { raw },
        HubInput::TalkSettingsOpened => LinkInput::TalkSettingsOpened,
        HubInput::TalkLevel { rms } => LinkInput::TalkLevel { rms },
        other => return Err(other),
    })
}

/// The inputs that belong to one link and may arrive wrapped in [`HubInput::Link`].
fn link_local(input: &LinkInput) -> bool {
    matches!(
        input,
        LinkInput::MailboxOpened { .. }
            | LinkInput::MailboxClosed { .. }
            | LinkInput::MailboxFrame { .. }
            | LinkInput::AttemptLocalDescription { .. }
            | LinkInput::AttemptLocalIce { .. }
            | LinkInput::AttemptDataOpen { .. }
            | LinkInput::AttemptDataMessage { .. }
            | LinkInput::AttemptDataClosed { .. }
            | LinkInput::AttemptDtlsFingerprint { .. }
            | LinkInput::AttemptPcState { .. }
            | LinkInput::TalkChimeDone { .. }
            | LinkInput::TalkRtpOutsideGrant { .. }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link::LONG_CAP_MS;
    use crate::link::SIGNALING_OPEN_TIMEOUT_MS;
    use crate::pairing::encode_psk;

    fn link_cfg(psk_byte: u8, seed_byte: u8) -> LinkConfig {
        LinkConfig::with_defaults(Role::Baby, encode_psk(&[psk_byte; 32]), &[seed_byte; 32])
    }

    fn hub_cfg() -> HubConfig {
        HubConfig {
            links: vec![link_cfg(7, 1), link_cfg(9, 2)],
            resume: Vec::new(),
        }
    }

    #[test]
    fn a_new_attempts_audio_starts_disabled() {
        let mut out = Out::new();
        push_actions(
            1,
            vec![
                LinkAction::CreateAttempt {
                    attempt: 4,
                    offerer: true,
                    ice_servers: Vec::new(),
                },
                LinkAction::CreateOffer { attempt: 4 },
            ],
            &mut out,
        );
        assert!(matches!(
            out.as_slice(),
            [
                HubAction::Link {
                    link: 1,
                    action: LinkAction::CreateAttempt { attempt: 4, .. }
                },
                HubAction::SetMic {
                    link: 1,
                    enabled: false
                },
                HubAction::Link {
                    link: 1,
                    action: LinkAction::CreateOffer { attempt: 4 }
                },
            ]
        ));
    }

    #[test]
    fn every_link_input_is_hub_wide_or_link_local_when_wrapped() {
        let status = DeviceStatus::default();
        let inputs = vec![
            LinkInput::Start { entropy: 1 },
            LinkInput::Stop,
            LinkInput::Tick,
            LinkInput::WallClock { unix_s: 1 },
            LinkInput::NetworkAvailable,
            LinkInput::AudioLevel { rms: 0.1 },
            LinkInput::TalkLevel { rms: 0.1 },
            LinkInput::DeviceStatus {
                status: status.clone(),
            },
            LinkInput::QuietApplied { state: status },
            LinkInput::SetNoiseGate {
                threshold: 0.1,
                hold_ms: 1,
            },
            LinkInput::SetTalkBack {
                enabled: true,
                level: TalkLevel::Medium,
                chime: true,
            },
            LinkInput::SetTalkMuted { muted: true },
            LinkInput::SetRawCapture { raw: true },
            LinkInput::TalkSettingsOpened,
            LinkInput::MailboxOpened { id: 0 },
            LinkInput::MailboxClosed {
                id: 0,
                reason: String::new(),
            },
            LinkInput::AttemptDataOpen { attempt: 1 },
            LinkInput::TalkChimeDone { attempt: 1 },
        ];
        for input in inputs {
            match HubInput::from_link(0, input.clone()) {
                HubInput::Link { input: wrapped, .. } => {
                    assert_eq!(wrapped, input);
                    assert!(link_local(&wrapped), "{wrapped:?} is neither");
                }
                other => assert!(!matches!(other, HubInput::Link { .. })),
            }
        }
    }

    /// The configuration-invariant tests of the hub constants (design 2, "Constants").
    #[test]
    fn the_constants_keep_their_documented_relations() {
        assert_eq!(MAX_PARENT_LINKS, 2);
        assert_eq!(JOIN_WINDOW_MS, 120_000);
        assert_eq!(PARENT_GRACE_MS, 300_000);
        assert_eq!(RELEASED_PROBE_OPEN_MS, 60_000);
        assert_eq!(RELEASED_PROBE_EVERY_MS, 600_000);
        assert_eq!(REJOIN_MIN_INTERVAL_MS, 10_000);
        // An opening is shorter than the cycle, so a released link is closed most of the time.
        const { assert!(RELEASED_PROBE_OPEN_MS < RELEASED_PROBE_EVERY_MS) };
        // An opening is long enough for the parent's reconnect cycle: a mailbox that has to be
        // opened first (the open timeout) and one more try at the slowest backoff.
        const { assert!(RELEASED_PROBE_OPEN_MS >= SIGNALING_OPEN_TIMEOUT_MS + LONG_CAP_MS) };
        // A rejoin lasts at least as long as an opening, and is rate-limited well below it.
        const { assert!(REJOIN_OPEN_MS >= RELEASED_PROBE_OPEN_MS) };
        const { assert!(REJOIN_MIN_INTERVAL_MS < REJOIN_OPEN_MS) };
        // The grace outlasts the join window and a missed deadline never outlasts an opening.
        const { assert!(PARENT_GRACE_MS > JOIN_WINDOW_MS) };
        const { assert!(RELEASE_DEFER_MS < RELEASED_PROBE_OPEN_MS) };
        // The other links stay excluded a short moment after a test tone ends: long enough for
        // the capture and sender buffers, much shorter than the tone itself.
        assert_eq!(crate::link::PROBE_EXCLUDE_TAIL_MS, 300);
        const { assert!(crate::link::PROBE_EXCLUDE_TAIL_MS >= 200) };
        const { assert!(crate::link::PROBE_EXCLUDE_TAIL_MS < 1_000) };
    }

    #[test]
    fn a_hub_needs_one_or_two_distinct_baby_pairings() {
        assert!(BabyHub::new(hub_cfg()).is_ok());
        let one = HubConfig {
            links: vec![link_cfg(7, 1)],
            resume: Vec::new(),
        };
        assert!(BabyHub::new(one).is_ok());
        let none = HubConfig {
            links: Vec::new(),
            resume: Vec::new(),
        };
        assert_eq!(BabyHub::new(none).err(), Some(ConfigError::InvalidHub));
        let three = HubConfig {
            links: vec![link_cfg(1, 1), link_cfg(2, 2), link_cfg(3, 3)],
            resume: Vec::new(),
        };
        assert_eq!(BabyHub::new(three).err(), Some(ConfigError::InvalidHub));
        let same = HubConfig {
            links: vec![link_cfg(7, 1), link_cfg(7, 2)],
            resume: Vec::new(),
        };
        assert_eq!(BabyHub::new(same).err(), Some(ConfigError::InvalidHub));
        let mut parent = hub_cfg();
        if let Some(l) = parent.links.get_mut(1) {
            l.role = Role::Parent;
        }
        assert_eq!(BabyHub::new(parent).err(), Some(ConfigError::InvalidHub));
        let mut resume = hub_cfg();
        resume.resume = vec![true];
        assert_eq!(BabyHub::new(resume).err(), Some(ConfigError::InvalidHub));
    }

    #[test]
    fn inputs_and_actions_round_trip_through_json() {
        let inputs = [
            HubInput::Start { entropy: 3 },
            HubInput::Stop,
            HubInput::Tick,
            HubInput::AudioLevel { rms: 0.5 },
            HubInput::SetTalkBack {
                link: 1,
                enabled: false,
                level: TalkLevel::Low,
                chime: true,
            },
            HubInput::ReopenJoin,
            HubInput::Link {
                link: 1,
                input: LinkInput::MailboxOpened { id: 2 },
            },
        ];
        for i in inputs {
            let json = serde_json::to_string(&i).unwrap();
            assert_eq!(
                serde_json::from_str::<HubInput>(&json).unwrap(),
                i,
                "{json}"
            );
        }
        let actions = [
            HubAction::SetMic {
                link: 0,
                enabled: true,
            },
            HubAction::Link {
                link: 1,
                action: LinkAction::CloseMailbox { id: 0 },
            },
            HubAction::Emit {
                event: HubEvent::LinkReleased {
                    link: 1,
                    reason: ReleaseReason::Grace,
                },
            },
            HubAction::Emit {
                event: HubEvent::TrustedChanged {
                    link: 0,
                    trusted: true,
                },
            },
            HubAction::Emit {
                event: HubEvent::Status {
                    status: HubStatus {
                        connected: 1,
                        total: 2,
                        links: vec![
                            HubLinkStatus {
                                link: 0,
                                state: HubLinkState::Connected,
                                needs_pair_again: false,
                            },
                            HubLinkStatus {
                                link: 1,
                                state: HubLinkState::Released,
                                needs_pair_again: true,
                            },
                        ],
                    },
                },
            },
        ];
        for a in actions {
            let json = serde_json::to_string(&a).unwrap();
            assert_eq!(
                serde_json::from_str::<HubAction>(&json).unwrap(),
                a,
                "{json}"
            );
        }
    }

    #[test]
    fn the_hub_config_is_redacted_in_debug() {
        let text = format!("{:?}", hub_cfg());
        assert!(text.contains("<redacted>"));
        assert!(!text.contains(&encode_psk(&[7; 32])));
    }

    #[test]
    fn inputs_before_start_do_nothing_but_settings() {
        let mut hub = BabyHub::new(hub_cfg()).unwrap();
        assert!(hub.handle(0, HubInput::Tick).is_empty());
        assert!(hub.handle(0, HubInput::AudioLevel { rms: 0.9 }).is_empty());
        assert!(hub.status().is_none());
        // Talk settings of a pairing are accepted before the start.
        assert!(
            hub.handle(
                0,
                HubInput::SetTalkBack {
                    link: 1,
                    enabled: false,
                    level: TalkLevel::Low,
                    chime: true,
                },
            )
            .is_empty()
        );
        // A link id outside the hub is ignored.
        assert!(
            hub.handle(
                0,
                HubInput::Link {
                    link: 9,
                    input: LinkInput::MailboxOpened { id: 0 },
                },
            )
            .is_empty()
        );
    }

    #[test]
    fn start_opens_one_mailbox_per_link_and_reports_both_waiting() {
        let mut cfg = hub_cfg();
        for l in &mut cfg.links {
            l.mailboxes = vec![crate::invite::InviteMailbox {
                kind: crate::mailbox::MailboxKind::Relay,
                url: "wss://relay.test".into(),
            }];
        }
        let mut hub = BabyHub::new(cfg).unwrap();
        let out = hub.handle(0, HubInput::Start { entropy: 1 });
        let opened: Vec<LinkId> = out
            .iter()
            .filter_map(|a| match a {
                HubAction::Link {
                    link,
                    action: LinkAction::OpenMailbox { .. },
                } => Some(*link),
                _ => None,
            })
            .collect();
        assert_eq!(opened, vec![0, 1]);
        let status = hub.status().unwrap();
        assert_eq!((status.connected, status.total), (0, 2));
        assert!(
            status
                .links
                .iter()
                .all(|l| l.state == HubLinkState::Waiting)
        );
        assert_ne!(hub.room_id(0), hub.room_id(1));
    }
}
