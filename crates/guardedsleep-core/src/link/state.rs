//! The state of a [`Link`], by concern. The behaviour lives in the sibling modules, one per
//! concern; this file only says what is kept.

use std::collections::VecDeque;

use chacha20::ChaCha20Rng;
use zeroize::Zeroize;

use super::LinkConfig;
use super::audio_tail::AudioTail;
use super::constants::{BREAKTHROUGH_LOUD_MS, BREAKTHROUGH_SPAN_MS};
use super::loud_accumulator::LoudAccumulator;
use super::rng::SplitMix64;
use super::secret::SecretBytes;
use super::status::LinkStatus;
use super::talk_flow::TalkCore;
use crate::attempt::Attempt;
use crate::envelope::{Reply, Sealed, SecretKey, SessionState};
use crate::invite::InviteMailbox;
use crate::mailbox::{MailboxId, MailboxSet};
use crate::noise::{ActivityWindow, GateParams, NoiseGate};
use crate::protocol::{DeviceStatus, GateRelation, IceCandidate, NoiseEventRef, OtherParent, Role};
use crate::time::DurationMs;

/// A parent's request for its own gate, with the values as the baby reports them.
pub(super) struct GateRequest {
    pub(super) set: super::gate_undo::GateValues,
    pub(super) sent_at: u64,
    /// The values before this request, for the undo it earns once applied; none for an undo
    /// itself or when the baby's earlier values are unknown.
    pub(super) prior: Option<super::gate_undo::GateValues>,
    /// The window ran out; a later matching status still turns it into applied.
    pub(super) failed: bool,
}

impl GateRequest {
    /// The window ran out and nobody has said so yet.
    pub(super) fn ran_out(&self, now: u64) -> bool {
        !self.failed && now.saturating_sub(self.sent_at) >= super::constants::GATE_REQUEST_WINDOW_MS
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Mode {
    Idle,
    Running,
    Failed(String),
    /// Parent: a baby with no place left said so (`places_full`): stopped, no escalation, no retry.
    PlacesFull,
    /// Parent: the baby said it removed this device (`places_removed`): stopped for good, no
    /// escalation, no retry, not even on a start; the platform deletes the pairing.
    Removed,
}

/// What the live attempt of a baby hub member is doing besides serving.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Phase {
    #[default]
    Open,
    /// The outcome `places_full` went out; the attempt stays open until `until`, then closes and
    /// the hub releases the link. Nothing but the close is heard or sent meanwhile.
    Refusing { until: u64 },
}

pub(super) struct Live {
    pub(super) attempt: Attempt,
}

/// A reachability check of the mailboxes while an attempt is verified.
pub(super) struct Probe {
    pub(super) started_at: u64,
    /// Mailboxes of the check that have not answered yet.
    pub(super) pending: Vec<MailboxId>,
    /// At least one mailbox answered.
    pub(super) ok: bool,
}

/// The parent's current noise event. It drives the escalation timer and, through `continued` and
/// `NoiseEnded`, the platform's alert screen.
pub(super) struct NoiseEvent {
    /// Counts up per link, from 1.
    pub(super) id: u64,
    pub(super) started: u64,
    /// The last non-probe noise alert or loud heartbeat.
    pub(super) last_loud: u64,
    /// Listen or `AcknowledgeNoise`.
    pub(super) acked: bool,
    /// The parent's talk, and the after-talk listen that follows it, cover the event: quiet like
    /// an acknowledgment, but it ends with the window and then the normal chain starts
    /// (`talk-then-listen` D2).
    pub(super) talk_covered: bool,
    /// The parent talked during the event: it counts as a reaction in `NoiseEnded`, even after the
    /// cover has ended.
    pub(super) talked: bool,
    /// The cover dropped while the child was quiet: the next loud report announces the alert as a
    /// fresh start (`NoiseAlertStarted`), once.
    pub(super) start_pending: bool,
    /// Paused when it began or paused since; restarts when the pause ends.
    pub(super) pause_acked: bool,
    /// A test alert (`TEST_COMPRESS_MS`): it ends by itself at `test_end`, so a test has no loud
    /// reports and no expiry by quiet.
    pub(super) test_end: Option<u64>,
    /// What of the alert sequence was already emitted.
    pub(super) alert: super::alert_sequence::AlertProgress,
}

/// An offer, answer or `request_offer` that waits for the peer's reply; sent once more after
/// `RESEND_AFTER_MS` (same envelope id).
pub(super) struct PendingResend {
    pub(super) sealed: Sealed,
    pub(super) sent_at: u64,
    pub(super) resent: bool,
}

/// Local candidates waiting for their batch.
pub(super) struct IceBuf {
    pub(super) aid: String,
    pub(super) candidates: Vec<IceCandidate>,
    pub(super) due: u64,
}

/// The peer's wall clock against ours.
#[derive(Default)]
pub(super) struct WallClock {
    /// Last `wall_clock` input (Unix seconds) and the monotonic time it arrived: the `here`
    /// message and the `clock_skew` comparison with the peer read it.
    pub(super) unix_s: Option<u64>,
    pub(super) at: u64,
    /// The peer's wall clock differs from ours by more than 10 minutes.
    pub(super) peer_skew: bool,
}

/// What a pinned pairing needs: the parent secret, its first-pairing window and the proofs.
#[derive(Default)]
pub(super) struct Trust {
    /// The pinned parent secret (baby: the pinned parent; parent: the one it drew).
    pub(super) pin: Option<SecretBytes>,
    /// Parent: a secret drawn at the first verification that the baby has not acknowledged yet.
    pub(super) pin_unacked: bool,
    /// The end of the first-pairing window (Unix seconds).
    pub(super) window_until: Option<u64>,
    /// Whether this run drew the secret without a window (tests, no invite expiry known).
    pub(super) drawn_in_run: bool,
    /// What the session layer was last told to require.
    pub(super) session_requires_tag: bool,
    /// Baby: an attempt arrived but no first parent may be pinned (window closed, nothing
    /// pinned): the pairing must be done again. Sticky cause in the status.
    pub(super) pair_again: bool,
    /// Baby with a pinned parent: a device on this pairing could not show the pin (an envelope
    /// without the parent tag, or a proof or secret that does not match). Sticky until an attempt
    /// is trusted; the hub reports it as `needs_pair_again` while the link is not connected.
    pub(super) pin_mismatch: bool,
    /// Parent: how often in a row the baby could not prove the secret.
    pub(super) baby_missing: u32,
    /// Parent: the baby repeatedly could not prove the secret. Sticky cause in the status.
    pub(super) baby_unrecognised: bool,
    /// Baby with a pinned parent: the attempt verified at the DTLS level but the parent proof is
    /// still due (deadline). While set, the microphone path, status, alerts and the heartbeat
    /// level stay closed to that attempt.
    pub(super) proof_due: Option<u64>,
    /// Baby: when the last `unknown_parent_attempt` warning went out (they are rate-limited).
    pub(super) last_parent_warn: Option<u64>,
    /// Baby hub member: both trusted places are taken by other parents (set by the hub from its
    /// live trusted set before every input), so a proven parent is refused, not trusted.
    pub(super) places_full: bool,
    /// Baby hub member: the live attempt is being refused (see [`Phase`]).
    pub(super) phase: Phase,
    /// Baby hub member: the refusal's linger is over; the hub takes this once and releases the link.
    pub(super) refusal_over: bool,
    /// Parent that was connected since its start: the baby said `places_full`. Sticky cause of the
    /// status until an attempt is trusted.
    pub(super) places_full_seen: bool,
    /// Parent: the four-digit check code drawn with the secret (`parent-invites-parent`).
    pub(super) check: Option<String>,
    /// Baby, pending invite link: the first pin is held, not stored, until the inviter confirms.
    pub(super) hold: bool,
    /// Baby, pending invite link: the pin of the device that proved the invite, in memory only.
    pub(super) held: Option<super::invite::HeldPin>,
    /// Baby, pending invite link: the inviter said no; a joiner that dials again hears it again. Parent: the decline was reported.
    pub(super) declined: bool,
}

impl Trust {
    /// Takes the parent secret out of the config: the core keeps the only (wiped-on-drop) copy.
    pub(super) fn from_config(cfg: &mut LinkConfig) -> Self {
        let pin = cfg.pinned_parent.take().and_then(|mut p| {
            let secret = SecretBytes::from_slice(&p.bytes);
            p.bytes.zeroize();
            secret
        });
        let pinned = pin.is_some();
        let window = cfg.pin_window_until_s;
        Self {
            pin_unacked: pinned && cfg.role == Role::Parent && window.is_some(),
            window_until: window,
            // A baby requires the parent's tag as soon as it holds a pin. A parent that is still
            // inside a first-pairing window does not require the baby's (the baby may never have
            // pinned); the pump turns it on once the window is known to be closed.
            session_requires_tag: pinned && cfg.role == Role::Baby,
            pin,
            ..Self::default()
        }
    }
}

/// While an attempt is verified: when the next reachability check is due, and the one running.
#[derive(Default)]
pub(super) struct ProbeState {
    pub(super) next_at: u64,
    pub(super) running: Option<Probe>,
}

/// Local ICE candidates leaving in batches.
#[derive(Default)]
pub(super) struct IceBatcher {
    pub(super) buf: Option<IceBuf>,
    pub(super) batches: u32,
    pub(super) last_flush: Option<u64>,
}

/// The sealed signaling envelope: its key, the sessions, replay windows and challenges of this
/// run, and what waits for an answer.
pub(super) struct Envelopes {
    /// The key of the sealed signaling envelope (`signaling-mailboxes`, "Sealed signaling envelope").
    pub(super) key: SecretKey,
    /// Sessions, replay windows and challenges of this run. Never cleared on a mailbox reopen.
    pub(super) sess: SessionState,
    /// The last `here` we sent that carries a challenge for a peer session that has not confirmed
    /// yet, and when it was first sent. If the peer's echo is lost, repeating exactly this message
    /// makes the peer (who confirmed us meanwhile) echo again (`envelope`, "a lost echo").
    pub(super) pending_reply: Option<(Reply, u64)>,
    pub(super) resend: Option<PendingResend>,
}

/// The (at most one) live attempt and when the next one may start.
pub(super) struct AttemptFlow {
    pub(super) live: Option<Live>,
    pub(super) next_handle: u32,
    pub(super) next_try_at: u64,
    pub(super) fail_count: u32,
    pub(super) hold_until: u64,
    /// Parent: deadline and own `aid` of the outstanding `request_offer`.
    pub(super) outstanding: Option<(u64, String)>,
    /// Baby: the `aid` of the latest valid `request_offer`.
    pub(super) pending_request: Option<String>,
    /// Baby: since when a peer has been ready without a `request_offer` having arrived. The baby
    /// offers on its own only after `BABY_OFFER_GRACE_MS`, so that the parent's request (which
    /// the parent sends as soon as it hears the baby) normally comes first and one attempt serves
    /// the setup.
    pub(super) ready_since: Option<u64>,
    /// The ids of the last [`CLOSED_ATTEMPTS_REMEMBERED`] closed attempts, newest last.
    pub(super) closed: VecDeque<ClosedAttempt>,
}

/// The attempt ids that frames of a closed attempt can carry.
pub(super) struct ClosedAttempt {
    pub(super) own: String,
    /// The offer id of the peer's attempt. Kept by the parent only: a baby's answer is already
    /// bound by its `re`, and a request id may legitimately come back.
    pub(super) offer: Option<String>,
}

impl Envelopes {
    pub(super) fn new(key: SecretKey, sess: SessionState) -> Self {
        Self {
            key,
            sess,
            pending_reply: None,
            resend: None,
        }
    }
}

impl Default for AttemptFlow {
    fn default() -> Self {
        Self {
            live: None,
            // Handles start at 1: 0 never names an attempt.
            next_handle: 1,
            next_try_at: 0,
            fail_count: 0,
            hold_until: 0,
            outstanding: None,
            pending_request: None,
            ready_since: None,
            closed: VecDeque::new(),
        }
    }
}

/// What the link knows about being connected, and the outage it is in otherwise.
#[derive(Default)]
pub(super) struct Outage {
    pub(super) ever_verified: bool,
    pub(super) verified_in_run: bool,
    pub(super) mismatches: u32,
    pub(super) media_failures: u32,
    pub(super) last_success_at: u64,
    pub(super) last_alive: Option<u64>,
    pub(super) start: Option<u64>,
    pub(super) max_level: u8,
    pub(super) lost_emitted: bool,
    pub(super) peer_stopped: bool,
    /// After a stop notice, wait until the peer left the room before offering again.
    pub(super) stop_pending_absence: bool,
    pub(super) ack_until: Option<u64>,
    pub(super) last_status: Option<LinkStatus>,
    /// The relay rejected our protocol version while a verified attempt kept running.
    pub(super) update_required: bool,
    /// A parent connection happened and its chime is not out yet (after the connected status).
    pub(super) chime_due: bool,
}

/// The parent's running (or just elapsed, until the next tick) pause of noise alerts.
#[derive(Debug, Clone)]
pub(super) struct Pause {
    /// Monotonic end time of the duration.
    pub(super) until: u64,
    /// The end of the undo window of a pause started with no running event.
    pub(super) undo_until: Option<u64>,
    /// The last loud report since the pause began; `None` while no noise was seen, which keeps
    /// the quiet rule from ending it.
    pub(super) last_loud: Option<u64>,
    /// The loud time since the pause began, for its breakthrough.
    pub(super) loud: LoudAccumulator,
}

impl Pause {
    pub(super) fn new(until: u64, undo_until: Option<u64>, last_loud: Option<u64>) -> Pause {
        Pause {
            until,
            undo_until,
            last_loud,
            loud: LoudAccumulator::new(BREAKTHROUGH_LOUD_MS, BREAKTHROUGH_SPAN_MS),
        }
    }
}

/// The parent's view of the baby: listen intent, pause, the noise event and the baby's status.
#[derive(Default)]
pub(super) struct ParentWatch {
    pub(super) listen_intent: bool,
    pub(super) pause: Option<Pause>,
    /// The last report of any kind from the baby (heartbeat or noise alert): a quiet end needs
    /// the reports to be coming in.
    pub(super) last_report: Option<u64>,
    /// The parent's alert setting (default: sound and vibration, both at once).
    pub(super) setting: super::alert_sequence::AlertSetting,
    /// The soft alert after a pause that ended through quiet.
    pub(super) soft: super::soft_window::SoftAlert,
    pub(super) event: Option<NoiseEvent>,
    /// The start-step settings and the limiter of the measurement.
    pub(super) ambient: super::ambient::Policy,
    /// The id of the last event that began.
    pub(super) last_event_id: u64,
    pub(super) peer_status: Option<DeviceStatus>,
    /// The last `GateControl` told, so only a change is told again.
    pub(super) gate_control: Option<bool>,
    pub(super) low_fired: bool,
    pub(super) critical_fired: bool,
    /// The going-to-the-baby claim, from either side of it.
    pub(super) claim: super::claim::ClaimWatch,
}

/// The baby's microphone, noise gate and status.
pub(super) struct BabyAudio {
    pub(super) gate: NoiseGate,
    /// Loud time of the last minute, for the heartbeat's `active` flag. No alarm depends on it.
    pub(super) activity: ActivityWindow,
    pub(super) parent_listen: bool,
    pub(super) noise_streaming: bool,
    /// The audio tail setting and the clocks it runs on (`noise-hold-and-audio-tail`): the last
    /// loud sample of a noise event that passed the hold, and when its gate turned quiet.
    pub(super) tail: AudioTail,
    pub(super) mic_enabled: bool,
    /// Baby: end of the probe tone this link's test alert runs (core clock).
    pub(super) probe_until: Option<u64>,
    /// Hub member only: the nonce of this start and the counter of the noise events, so that the
    /// links of one hub give one event one id (`multi-parent-pairings`).
    pub(super) event_nonce: Option<u32>,
    pub(super) event_seq: u32,
    /// The id of the noise event that started last, carried by its `noise_alert`.
    pub(super) event: Option<NoiseEventRef>,
    /// Hub member only: what the hub told about the other parent device, sent in the status.
    pub(super) other_parent: Option<OtherParent>,
    /// The relation of the other parent's gate to this link's (`SetOtherParent`).
    pub(super) other_parent_gate: Option<GateRelation>,
    /// The hub's word on the permission and the run's manage changes (`SetManageInfo`).
    pub(super) manage_info: Option<(bool, u8)>,
    /// Hub member only: a `noise_ack` of the parent that the hub has not taken yet.
    pub(super) claim_ack: Option<super::claim::ClaimAck>,
    /// Hub member only: a trusted parent sent `reopen_join` that the hub has not taken yet.
    pub(super) rejoin_asked: bool,
    /// Hub member only: manage requests of a trusted manager that the hub has not taken yet.
    pub(super) manage_asked: Vec<super::manage::ManageAsk>,
    /// Pending invite link only: what the joining device did, until the hub takes it.
    pub(super) joined: Option<super::invite::JoinNote>,
    /// Hub member only: the hub runs the one noise gate; this link gets its outcome and holds
    /// the level samples and gate restarts the hub has not taken yet.
    pub(super) hub_gated: bool,
    pub(super) gate_sample: Option<f64>,
    /// The gate a parent set over its own link, for the hub to copy into that link's gate, once.
    /// Only the hub drains it (`take_own_gate_change`); a lone link never does, so it stays set.
    pub(super) own_gate_change: Option<GateParams>,
    pub(super) gate_restart: bool,
    pub(super) alert_log: VecDeque<(u64, f64)>,
    pub(super) alert_log_dropped_t: Option<u64>,
    /// Hub member only: the hub seeded the events since this link was released (`since`, and
    /// whether they are all of them); the first missed-events report uses them.
    pub(super) released_seed: Option<(u64, bool)>,
    pub(super) audio_seen: bool,
    pub(super) last_audio_at: Option<u64>,
    /// Whether the last look found a trusted connection, and since when the current one is. The
    /// silence of the microphone is counted from there: capture may deliver nothing without one.
    pub(super) trusted: bool,
    pub(super) trusted_since: u64,
    /// Longest gap between audio samples inside the current outage.
    pub(super) outage_max_gap: u64,
    pub(super) zero_since: Option<u64>,
    pub(super) mic_silent: bool,
    pub(super) platform_status: DeviceStatus,
    pub(super) last_sent_status: Option<DeviceStatus>,
    pub(super) last_quiet_at: Option<u64>,
    /// Baby: when the last gate request was applied; parent: when the last one was sent. A
    /// dropped or refused request leaves it alone; it outlives attempts.
    pub(super) last_gate_request_at: Option<u64>,
    /// Parent: the latest request for its own gate and where it stands.
    pub(super) gate_request: Option<GateRequest>,
    /// Parent: the one-step undo of the last applied change, while it is offered.
    pub(super) gate_undo: Option<super::gate_undo::GateUndo>,
    /// The platform has reported a status at least once.
    pub(super) platform_status_seen: bool,
    /// Clock value of the last status answer to a dropped quiet request.
    pub(super) last_answer_at: Option<u64>,
}

impl BabyAudio {
    pub(super) fn new(gate: NoiseGate) -> Self {
        Self {
            gate,
            activity: ActivityWindow::default(),
            parent_listen: false,
            noise_streaming: false,
            tail: AudioTail::new(DurationMs::new(super::constants::DEFAULT_AUDIO_TAIL_MS)),
            mic_enabled: false,
            probe_until: None,
            event_nonce: None,
            event_seq: 0,
            event: None,
            other_parent: None,
            other_parent_gate: None,
            manage_info: None,
            claim_ack: None,
            rejoin_asked: false,
            manage_asked: Vec::new(),
            joined: None,
            hub_gated: false,
            gate_sample: None,
            own_gate_change: None,
            gate_restart: false,
            alert_log: VecDeque::new(),
            alert_log_dropped_t: None,
            released_seed: None,
            audio_seen: false,
            last_audio_at: None,
            trusted: false,
            trusted_since: 0,
            outage_max_gap: 0,
            zero_since: None,
            mic_silent: false,
            platform_status: DeviceStatus::default(),
            last_sent_status: None,
            last_quiet_at: None,
            last_gate_request_at: None,
            gate_request: None,
            gate_undo: None,
            platform_status_seen: false,
            last_answer_at: None,
        }
    }
}

/// One monitoring relationship from `start` to `stop`; see the module documentation.
pub struct Link {
    pub(super) cfg: LinkConfig,
    pub(super) psk: Vec<u8>,
    pub(super) room: String,
    pub(super) liveness_ms: u64,
    pub(super) mode: Mode,
    pub(super) has_started: bool,
    /// The link belongs to a `BabyHub`: its noise alerts carry event ids.
    pub(super) hub_nonce: Option<u32>,
    pub(super) now: u64,
    pub(super) started_at: u64,
    pub(super) rng: SplitMix64,
    /// Cryptographic generator for nonces and secrets, seeded from `LinkConfig::seed`. Kept across
    /// `start` so a restarted `Link` never replays a nonce stream. Consumed by the envelope
    /// (`alpha-connection-model` tasks 2.2 and 3.2).
    pub(super) csprng: Option<ChaCha20Rng>,
    pub(super) wall: WallClock,
    pub(super) trust: Trust,
    /// The calm hints currently raised (`clock_skew`, `recovery_path_unavailable`).
    pub(super) hints: Vec<&'static str>,
    pub(super) probe: ProbeState,
    /// The mailbox set with the transport state of each.
    pub(super) mb: MailboxSet,
    /// Baby: the platform's LAN listener, as the `l:` entry of the mailbox update (`lan_listener.rs`).
    pub(super) own_lan: Option<InviteMailbox>,
    pub(super) ice: IceBatcher,
    pub(super) env: Envelopes,
    pub(super) flow: AttemptFlow,
    pub(super) outage: Outage,
    /// The not-connected chain (`chain.rs`).
    pub(super) chain: super::chain::Chain,
    pub(super) watch: ParentWatch,
    pub(super) audio: BabyAudio,
    /// The quality rating of the verified link (`quality_flow.rs`).
    pub(super) quality: super::quality_flow::QualityFlow,
    /// Baby: path, leak and resume facts for the parent's status.
    pub(super) baby_facts: super::quality_flow::BabyLinkFacts,
    /// Talk-back, both roles (`talk_flow.rs`).
    pub(super) talk: TalkCore,
    /// Parent: maps alert events to the copies for the user's outputs (`handle.rs`).
    pub(super) outputs: crate::output::OutputMapper,
}

// The PSK and the seed live on in this object as plain bytes and text (the seal key and the
// parent secret wipe themselves): a forgotten pairing's link leaves no copy behind
// (`baby-hub-five-parents`, design section 5; zeroize: https://docs.rs/zeroize).
impl Drop for Link {
    fn drop(&mut self) {
        self.psk.zeroize();
        self.cfg.psk_b64url.zeroize();
        self.cfg.seed.zeroize();
    }
}
