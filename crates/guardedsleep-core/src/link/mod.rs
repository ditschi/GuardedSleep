//! `Link`: one monitoring relationship from `start` to `stop` (ADR-017 §2-§11). It owns the
//! mailbox set (the relay mailbox, `mailbox`), the sessions of the sealed signaling envelope, the
//! (at most one) live `Attempt`, liveness, escalation, listen intent, pause, peer status and the
//! baby's missed-event buffer. Platforms talk only to the
//! `Link`: they feed [`LinkInput`]s with a **monotonic** millisecond clock (it must keep running
//! in deep sleep; `Date.now()` clamped to never go backwards on the web) and execute the returned
//! [`LinkAction`]s. Call `tick` at least every 500 ms while monitoring; Doze gaps are time jumps.
//!
//! Platform contract worth stating plainly:
//! - After `close_mailbox` the platform must discard further events of that socket, and a failed
//!   `open_mailbox` is reported as `mailbox_closed`. Every signaling message on the relay mailbox
//!   is a sealed envelope (`envelope`); the platform forwards the frames and never reads them.
//! - After `close_attempt` the platform may still deliver late callbacks for that handle; the
//!   core drops them.
//! - `close_attempt` is always emitted before the `create_attempt` that replaces it.

// Peer-supplied messages flow through here: return errors instead of panicking (AGENTS.md §5.3).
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

mod action;
mod alert_sequence;
mod ambient;
mod attempt;
mod audio;
mod audio_tail;
mod build;
mod chain;
mod child_state;
mod clock;
mod config;
mod constants;
mod escalation;
mod event;
mod gate_request;
mod gate_undo;
mod group;
mod handle;
mod hints;
mod housekeeping;
mod hub_gate;
mod hub_view;
mod ice_batch;
mod inbound;
mod input;
mod invite;
mod lan_candidates;
mod lan_listener;
mod levels;
mod lifecycle;
mod listen;
mod loud_accumulator;
mod mailbox_update;
mod manage;
mod message_keys;
mod missed_events;
mod negotiation;
mod noise_event;
mod outbound;
mod peer_event;
mod peer_messages;
mod peers;
mod pin;
mod presence;
mod proofs;
mod quality;
mod quality_flow;
mod reachability;
mod redact;
mod retry;
mod rng;
mod routing_probe;
mod secret;
mod signaling;
mod soft_window;
mod state;
mod status;
mod talk_flow;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
mod verified;

pub use alert_sequence::{AlertPreset, AlertSetting, AlertSettingError};
pub use ambient::StartVolumeWord;
pub(crate) use child_state::ChildInbound;
pub use config::SEED_LEN;
pub use constants::{
    ALERT_DELAYS_MS, ALERT_TONE_MS, CHILD_STATE_LOST_MS, CHILD_STATE_RATE_MS,
    CHILD_STATE_REFRESH_MS, CHILD_STATE_SEEN_MS, CHILD_STATE_STALE_MS, CHILD_STATE_STAY_CEILING_MS,
    CHILD_STATE_VISIT_CEILING_MS, DEFAULT_AUDIO_TAIL_MS, MAX_AUDIO_TAIL_MS, MAX_HEARTBEAT_MS,
    MIN_AUDIO_TAIL_MS, MIN_HEARTBEAT_MS, PAUSE_DEFAULT_MS, PAUSE_EXTEND_MS, PROBE_TAIL_MS,
    PROBE_TONE_HZ, PROBE_TONE_MS, PROBE_TONE_RMS, SILENCE_REQUEST_WINDOW_MS,
};
pub(crate) use constants::{ALERT_LOG_CAP, MAX_AUDIO_GAP_MS};
pub use event::{GateRequestState, GateSource, LinkEvent};
pub(crate) use hub_gate::GateOutcome;
#[cfg(test)]
pub(crate) use invite::CheckCode;
pub(crate) use invite::JoinNote;
pub(crate) use levels::round4;
pub(crate) use manage::ManageAsk;
#[cfg(test)]
pub(crate) use proofs::ParentName;
// (ChainToneKind is defined below with the other binding types.)
pub use message_keys::message_keys;
pub use quality::{IceStats, LinkQuality, QualityCause, QualityModel, QualityRating};
pub use redact::{PARENT_PIN_REDACTED, carries_parent_pin};
pub use state::Link;
pub use status::{AlertMode, LinkState, LinkStatus};

pub use crate::noise::{MAX_NOISE_THRESHOLD, MIN_NOISE_THRESHOLD};

// The types the bindings expose are defined here, so that their public path is `link::..`.

use serde::{Deserialize, Serialize};

use crate::ice::IceServer;
use crate::invite::InviteMailbox;
use crate::mailbox::{MailboxId, MailboxKind};
use crate::pairing::ParentSecret;
use crate::protocol::{ChildStateMode, ChildStateReason, DeviceStatus, IceCandidate, Role};
use crate::talk::TalkLevel;

/// When one alert channel (vibration or sound) starts: `on` and the delay after the event start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct ChannelPlan {
    pub on: bool,
    pub delay_ms: u64,
}

/// An alert channel that has a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum AlertChannel {
    Vibration,
    Sound,
}

/// Why Quiet ended (`one-quiet-rule`, design D1): its time, the user's tap, or the breakthrough.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum PauseEndReason {
    Duration,
    Manual,
    Breakthrough,
}

// What the platform feeds into the link.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum LinkInput {
    Start {
        entropy: u64,
    },
    /// The platform's wall clock in Unix seconds: at start, with ticks and after a time change.
    /// Read for the `here` message and the `clock_skew` comparison with the peer only; never used
    /// for liveness or escalation, which run on the monotonic clock.
    WallClock {
        unix_s: u64,
    },
    Stop,
    /// Parent: "I'm checking" - mute levels 2-3 for 5 minutes.
    AcknowledgeAlarm,
    /// Parent: "OK, stop here too" on the notice that the baby stopped on purpose. Stops the link
    /// only while it is still `peer_stopped` and no new attempt has begun; ignored otherwise (a stale
    /// tap after the baby started a new session must not stop monitoring).
    AcknowledgePeerStopped,
    /// Parent: "Keep trying" on the 5-minute prompt: restart the not-connected chain.
    KeepTrying,
    /// The platform's network changed or came back: retry immediately, reset the backoff.
    NetworkAvailable,
    /// The socket of mailbox `id` opened (the answer to `open_mailbox`).
    MailboxOpened {
        id: MailboxId,
    },
    /// The socket of mailbox `id` closed or failed to open (`reason` is diagnostic, not a UI key).
    /// Also the answer to a refused `open_mailbox`.
    MailboxClosed {
        id: MailboxId,
        reason: String,
    },
    /// One inbound frame of mailbox `id`. `bytes` is the WebSocket text frame (UTF-8): every
    /// mailbox kind speaks JSON text frames.
    MailboxFrame {
        id: MailboxId,
        bytes: String,
    },
    /// Parent: the platform's service discovery found a possible LAN signaling listener of the
    /// baby at `host:port` (an IP literal). The core accepts only RFC 1918 and unique-local
    /// addresses, tries admission against them while no mailbox works, at most 4 times a minute,
    /// and keeps the one that admits us (`offline-lan`, "Recovery after a LAN address change").
    LanCandidate {
        host: String,
        port: u16,
    },
    /// Baby: the platform's LAN signaling listener is up at `host:port` (an IP literal), or has a
    /// new address. The core sends it to the parent as the `l:` entry of the mailbox update after
    /// each verification and whenever it changes while verified. Only RFC 1918 and unique-local
    /// addresses are accepted. The baby's configured mailboxes need not name the listener: this
    /// input is its source (`offline-lan`, "Recovery after a LAN address change").
    ///
    /// With `join` the core also keeps one mailbox of its own at this address, so a parent meets
    /// the baby in the listener's room without internet (`offline-lan`, "The Android baby unit
    /// waits on its own listener"). It is opened only if the platform can reach its own listener
    /// without a socket; without `join` the core never opens the address.
    LanListener {
        host: String,
        port: u16,
        /// The platform offers a path into its own listener, so the core keeps a mailbox there.
        #[serde(default)]
        join: bool,
    },
    /// Baby: the LAN listener stopped. The parent keeps the last address it was told; the next
    /// `LanListener` replaces it.
    LanListenerStopped,
    AttemptLocalDescription {
        attempt: u32,
        sdp_type: String,
        sdp: String,
    },
    AttemptLocalIce {
        attempt: u32,
        candidate: IceCandidate,
    },
    AttemptDataOpen {
        attempt: u32,
    },
    AttemptDataMessage {
        attempt: u32,
        text: String,
    },
    AttemptDataClosed {
        attempt: u32,
    },
    /// The SHA-256 fingerprint of the remote DTLS certificate, read from the WebRTC stats
    /// (`RTCCertificateStats` of the remote certificate) once DTLS connected. Colon-separated hex
    /// (`AB:CD:...`) or plain hex. Required for verification unless
    /// `LinkConfig::require_dtls_fingerprint` is off.
    AttemptDtlsFingerprint {
        attempt: u32,
        fingerprint: String,
    },
    /// `RTCPeerConnectionState` as lowercase string.
    AttemptPcState {
        attempt: u32,
        state: String,
    },
    /// Baby: microphone RMS 0..1, sampled ~10 Hz.
    AudioLevel {
        rms: f64,
    },
    /// Baby: current phone state (the core adds `mic_silent` itself).
    DeviceStatus {
        status: DeviceStatus,
    },
    /// Baby: change the noise gate while running. Out-of-range values (threshold `MIN_NOISE_THRESHOLD..=MAX_NOISE_THRESHOLD`,
    /// `hold_ms` 1000..=15000) are ignored. A running loud state is kept (see `NoiseGate`).
    /// `window_ms` is optional (2000..=60000 and at least twice the hold time that will hold); a
    /// change without it raises the window to twice the hold when it is smaller, as a parent's request does.
    SetNoiseGate {
        threshold: f64,
        hold_ms: u64,
        window_ms: Option<u64>,
    },
    /// Baby hub link: this link's own gate values come back after a restart (the platform keeps
    /// them per pairing). The link takes them as its own, as if its parent had asked, so a later
    /// change of the baby's default leaves them alone; values equal to the current gate change
    /// nothing. Out-of-range values (and a window under twice the hold time) are ignored.
    RestoreOwnGate {
        threshold: f64,
        hold_ms: u64,
        window_ms: u64,
    },
    /// Baby: change the audio tail while running (`tail_ms` 2000..=60000; out-of-range values are
    /// ignored). A shorter tail closes the microphone path at once when the tail was running,
    /// never before the gate's 2 s release.
    SetAudioTail {
        tail_ms: u64,
    },
    /// The platform's ICE statistics of the live attempt, every 5 s (`quiet-link-no-rtp`).
    IceStats {
        attempt: u32,
        stats: IceStats,
    },
    /// The platform's RTP loss fraction (0..=1) of the live attempt while audio flows.
    RtpLoss {
        fraction: f64,
    },
    /// Baby: the audio sender kept sending `kbps` kbit/s while it was meant to send nothing.
    QuietSendLeak {
        kbps: u32,
    },
    /// Baby: no packets flowed within 1 s after the microphone was attached.
    AudioResumeFailed,
    /// Parent: stream audio continuously.
    SetListen {
        enabled: bool,
    },
    /// Parent: "+1 min" of a running Listen (`one-quiet-rule` D3). Red stub: does nothing yet.
    ExtendListen,
    /// Parent: ask the baby for one synthetic alert.
    RequestProbe,
    /// Parent: the alert setting (`rework-noise-alerting`, design "Core API sketch"). The display
    /// is always on and has no plan.
    SetAlertSetting {
        vibration: ChannelPlan,
        sound: ChannelPlan,
    },
    /// Parent: the device setting "Adapt start volume to surroundings"
    /// (`adapt-alert-volume-to-surroundings`); off by default, never part of a preset.
    SetAdaptStartVolume {
        enabled: bool,
    },
    /// Parent: the fixed start step, used without a usable measurement; never below the minimum.
    SetFixedStartLevel {
        step: u8,
    },
    /// Parent: whether the microphone permission is granted. Without it no measurement is asked.
    SetMicrophoneAllowed {
        allowed: bool,
    },
    /// Parent: whether the phone's audio output is its own speaker (not headphones or Bluetooth).
    /// Assumed true until told. Off the speaker nothing is measured and the audio starts at the
    /// minimum step.
    SetSpeakerRoute {
        speaker: bool,
    },
    /// Parent: the answer to `measure_ambient`: the RMS of each 100 ms frame of the window.
    AmbientFrames {
        values: Vec<f64>,
    },
    /// Parent: the measurement failed (capture error, route changed).
    AmbientUnavailable,
    /// Parent: Quiet (the pause) for [`PAUSE_DEFAULT_MS`] from now (the alert or the monitor).
    /// It acknowledges a running event.
    StartPause,
    /// Parent: end the pause at once (banner "End").
    EndPause,
    /// Parent: "+10 min" of Quiet: the end becomes `min(end + 10 min, now + 30 min)`. Does
    /// nothing while no Quiet runs.
    ExtendPause,
    /// Parent: restore the pause of an earlier run after a restart: it ends at `until_ms` (the
    /// core's monotonic clock, converted by the platform from its stored wall time). A pause that
    /// is already over is not restored.
    RestorePause {
        until_ms: u64,
    },
    /// Parent: restore the soft window of an earlier run after a restart: it ends at `until_ms`
    /// (the core's monotonic clock, converted by the platform from its stored wall time).
    RestoreSoftWindow {
        until_ms: u64,
    },
    /// Parent: the user reacted to the current noise event (Stop sound, Stop vibration). Listen
    /// and pause acknowledge through their own inputs.
    AcknowledgeNoise,
    /// Parent: "I'm with the child" (`Visit` or `Stay`; `one-quiet-rule` D5). A repeat is a
    /// confirmation. The core refreshes it every 20 s and sends it again after a link-up.
    StartChildState {
        mode: ChildStateMode,
    },
    /// Parent: the holder ends its state (`Ended`, or `Stopped` when the monitoring stops).
    EndChildState {
        reason: ChildStateReason,
    },
    /// Parent: the holder answers the question "still with the child?" with yes
    /// (`one-quiet-rule` D5). The core sends a new `visit` and restarts the question timer.
    ConfirmChildState,
    /// Parent: "Alerts on" on the silenced device (`one-quiet-rule` D5): ends the silence on this
    /// device only; the other parent's state is unchanged.
    AlertsOn,
    /// Parent: ask the baby unit to let the other parent device join again (`reopen_join` over
    /// the DataChannel; `multi-parent-pairings`, "Rejoin limits"). The baby unit decides.
    RequestRejoin,
    /// Parent: ask the baby unit for the list of saved parent devices (`parent-manager-role`).
    RequestManageList,
    /// Parent: ask the baby unit to remove the saved parent device `id` of the last list.
    RemoveParentDevice {
        id: u32,
    },
    /// Parent (manager): ask the baby unit for an invite for another parent device
    /// (`parent-invites-parent`). The platform asks only while the device is unlocked.
    RequestInvite,
    /// Parent (manager): drop the open invite and whatever waits on it.
    CancelInvite,
    /// Parent (manager): answer "Add" (`accept`) or "Not this device" for the waiting device.
    ConfirmInvite {
        accept: bool,
    },
    /// Baby hub member: what the hub knows of the other parent device, told to this link's parent
    /// in its status (`multi-parent-pairings`). The hub sends it; platforms never do.
    SetOtherParent {
        state: crate::protocol::OtherParent,
        /// The other connected parent's gate against this link's own; `None` leaves it out.
        gate: Option<crate::protocol::GateRelation>,
    },
    /// Baby hub member: the permission of this pairing and the manage changes of the run (a count
    /// for the notice, no limit), told to this link's parent in its status
    /// (`parent-manager-role`). The hub sends it.
    SetManageInfo {
        manager: bool,
        changes: u8,
    },
    /// Parent: ask the baby phone to go silent. There is no remote "off".
    RequestQuiet,
    /// Parent: set the threshold, the hold time, the window or any of them of this parent's own link on the baby.
    /// Out-of-range or empty requests are dropped (`parent-adjusts-sensitivity` D1).
    RequestNoiseGate {
        threshold: Option<f64>,
        hold_ms: Option<u64>,
        window_ms: Option<u64>,
    },
    /// Parent: send this parent's previous values again, if its undo precondition holds
    /// (`parent-adjusts-sensitivity` D10). Stub of the red step: does nothing yet.
    UndoNoiseGate,
    /// Baby: result of `apply_quiet` (fresh phone state).
    QuietApplied {
        state: DeviceStatus,
    },
    /// Parent: the talk button went down (`pressed: true`) or up. The platform feeds it only with
    /// the microphone permission and an unlocked device (`talk-back` "Push-to-talk"); the core
    /// ignores a press without a verified link.
    SetTalk {
        pressed: bool,
    },
    /// Parent: the microphone is attached to the talk sender (the answer to
    /// `set_talk_mic { enabled: true }`). "Speak now" shows only after this.
    TalkMicAttached,
    /// Parent: the microphone failed or its permission was revoked; the talk ends.
    TalkMicFailed,
    /// Parent: an alert sound or vibration is due; a running talk ends first.
    AlertPreemptsTalk,
    /// Baby: the chime of `play_talk_chime` ended.
    TalkChimeDone {
        attempt: u32,
    },
    /// Baby: the talk-back settings of this pairing (local only; no message changes them). They
    /// are kept across `stop` and `start`, and also accepted before `start`.
    SetTalkBack {
        enabled: bool,
        level: TalkLevel,
        chime: bool,
    },
    /// Baby: an adult opened the talk-back settings (ends the "may not be audible" warning).
    TalkSettingsOpened,
    /// Baby: the platform cannot make a talk audible right now (the volume could not be set, the
    /// output is unavailable); the core then reports `muted` and denies requests as muted. Alarms
    /// blocked by Do Not Disturb are read from the device status. Kept across `stop`.
    SetTalkMuted {
        muted: bool,
    },
    /// Baby: the platform captures without echo cancellation (`quiet-link-no-rtp`). Until it says
    /// so, the playback check reports `unknown`. Kept across `stop`.
    SetRawCapture {
        raw: bool,
    },
    /// Baby: the media layer received talk RTP on `attempt` outside a playback lease.
    TalkRtpOutsideGrant {
        attempt: u32,
    },
    /// Baby: RMS 0..1 of the incoming talk audio while it plays (the remote level of the talk
    /// receiver), about 10 Hz.
    TalkLevel {
        rms: f64,
    },
    Tick,
}

// What the link asks the platform to do.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum LinkAction {
    /// Open a socket to exactly `url` for mailbox `id`.
    /// After `close_mailbox` the platform discards further events of that socket; a failed open is
    /// reported as `mailbox_closed`.
    OpenMailbox {
        id: MailboxId,
        kind: MailboxKind,
        url: String,
    },
    /// Send one WebSocket text frame on mailbox `id`.
    MailboxSend {
        id: MailboxId,
        frame: String,
    },
    CloseMailbox {
        id: MailboxId,
    },
    /// `ice_servers`: the STUN/TURN servers of the pairing's relays for this attempt (design
    /// section 7); the platform adds a user-entered TURN server. Empty (and then omitted) for a
    /// pairing without a relay mailbox: host candidates only.
    CreateAttempt {
        attempt: u32,
        offerer: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        ice_servers: Vec<IceServer>,
    },
    CloseAttempt {
        attempt: u32,
    },
    CreateOffer {
        attempt: u32,
    },
    SetRemoteDescription {
        attempt: u32,
        sdp_type: String,
        sdp: String,
    },
    CreateAnswer {
        attempt: u32,
    },
    AddIceCandidate {
        attempt: u32,
        candidate: IceCandidate,
    },
    SendData {
        attempt: u32,
        text: String,
    },
    SetMicEnabled {
        enabled: bool,
    },
    /// Baby: write a sine of `hz` and `rms` for `ms` into the audio of this link, on top of the
    /// real microphone (never to a speaker). The platform measures the level for the gate before
    /// it mixes the tone in. A test alert starts it; the values are the core's constants.
    ProbeTone {
        hz: u32,
        ms: u64,
        rms: f64,
    },
    /// Baby: switch the phone to silent (ringer / DND), then answer with `quiet_applied`.
    ApplyQuiet,
    /// Parent: attach (`enabled`) or detach and dispose the microphone on the talk sender of
    /// `attempt`. Always `false` when a talk ends, whatever the reason.
    SetTalkMic {
        attempt: u32,
        enabled: bool,
    },
    /// Parent: mute (`ducked`) or resume the baby's audio of `attempt` while the button is held
    /// (half duplex). Alerts are not affected.
    SetPlaybackDucked {
        attempt: u32,
        ducked: bool,
    },
    /// Baby: play the talk chime at `level`, then report `talk_chime_done`. A later
    /// `set_talk_playback { enabled: false }` cancels it.
    PlayTalkChime {
        attempt: u32,
        level: TalkLevel,
    },
    /// Baby: open (`enabled`) or close the playback of the talk line of `attempt`. Opening is a
    /// lease: the media layer closes it by itself at `until_ms` (the core's clock), so a lost stop
    /// cannot leave the speaker on. Every other attempt's talk receiver stays disabled. Closing
    /// also cancels a running chime; `level`, `fade_in_ms` and `until_ms` then carry no meaning.
    SetTalkPlayback {
        attempt: u32,
        enabled: bool,
        level: TalkLevel,
        fade_in_ms: u64,
        until_ms: u64,
    },
    /// Parent: measure the room for `window_ms` and answer with `ambient_frames` (or
    /// `ambient_unavailable`). Asked at most once per event and per 60 s.
    MeasureAmbient {
        window_ms: u64,
    },
    /// Parent: persist "connected since the user started" into the sealed pairing record, before
    /// the `connected` state is shown.
    PersistConnected,
    /// Parent: clear the resume state, so a process restart never resumes this run.
    ClearResume,
    Emit {
        event: LinkEvent,
    },
    /// Parent: a copy of an alert event for the user's outputs. It comes after every alert
    /// effect of the same input; the platform renders it with its wall clock.
    Output {
        event: crate::output::OutputEvent,
    },
}

/// Which tone of the not-connected chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum ChainToneKind {
    Soft,
    Urgent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct LinkConfig {
    pub role: Role,
    /// Pairing PSK (base64url). The room id is derived from it.
    pub psk_b64url: String,
    /// 32 fresh random bytes for the in-core CSPRNG (envelope nonces, session nonces, parent
    /// secret). The platform draws a new seed for every run (Android `SecureRandom`, web
    /// `crypto.getRandomValues`); reusing one would repeat nonces under a long-lived key.
    /// Secret-class: never logged. `Link::new` fails without exactly 32 bytes, takes the bytes
    /// and wipes its copy. JSON form: 64 hex characters.
    #[serde(with = "config::seed_hex")]
    #[cfg_attr(feature = "tsify", tsify(type = "string"))]
    pub seed: Vec<u8>,
    /// The PSK was verified successfully in an earlier run, so a mismatch is never terminal.
    #[serde(default)]
    pub paired_before: bool,
    /// This run belongs to a session that has already connected since the user started it
    /// (a resume after process death); a user start passes `false`.
    #[serde(default)]
    pub connected_since_start: bool,
    /// 5000..=10000 (`MAX_HEARTBEAT_MS`, tied to the loud window).
    pub heartbeat_interval_ms: u64,
    /// Escalation level 2 starts this long after the last sign of life.
    pub alarm_after_ms: u64,
    pub noise_threshold: f64,
    pub noise_hold_ms: u64,
    /// The window of the loud-time rule, 2000..=60000 and at least twice the hold time.
    #[serde(default = "default_window_ms")]
    pub window_ms: u64,
    /// How long the microphone path stays open after the last loud sample, 2000..=60000. Not
    /// synced to the parent (`noise-hold-and-audio-tail`, D5).
    #[serde(default = "default_audio_tail_ms")]
    pub audio_tail_ms: u64,
    /// A link only becomes verified once the platform also reported the remote DTLS certificate
    /// fingerprint (`attempt_dtls_fingerprint`) and it matches the remote SDP. Defaults to `true`;
    /// switch off only for a platform that cannot read WebRTC certificate stats.
    #[serde(default = "default_true")]
    pub require_dtls_fingerprint: bool,
    /// The parent secret the platform persisted from the last [`LinkEvent::ParentPinned`] (baby:
    /// the pinned parent; parent: the secret it drew, acknowledged or not). `None` before the first
    /// pairing. Secret-class: never logged; `Link::new` takes the bytes and wipes its copy. JSON
    /// form: 64 hex characters.
    #[serde(default)]
    #[cfg_attr(feature = "tsify", tsify(optional, type = "string"))]
    pub pinned_parent: Option<ParentSecret>,
    /// The end of the first-pairing window in Unix seconds: the expiry of the invite. Parent:
    /// the raw secret is sent only before it (give the parsed invite's expiry on the first run and
    /// the last `window_until_s` of `ParentPinned` on later runs; `None` after the baby
    /// acknowledged, so the parent only proves). Baby: `parent_pin` is accepted only before it;
    /// with `None` a baby that was paired before accepts no first parent at all.
    #[serde(default)]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub pin_window_until_s: Option<u64>,
    /// Parent: this device's name, sent to the baby over the verified DataChannel only (at most 64
    /// characters, control characters removed). Empty: no name. Never a fingerprint or an id.
    #[serde(default)]
    pub device_name: String,
    /// The pairing's mailbox set: every `relay` and `lan` entry is one relay mailbox the core opens
    /// at that address. Baby: the set is also sent to the parent after each verification (the
    /// mailbox update); empty: none is sent.
    #[serde(default)]
    pub mailboxes: Vec<InviteMailbox>,
    /// Development builds only: accept loopback `l:` entries in a received mailbox update, like
    /// `parse_invite`'s flag of the same name.
    #[serde(default)]
    pub allow_dev_loopback: bool,
    /// "Only same Wi-Fi or my own server" (`alpha-connection-model` design section 8). With it on
    /// the core drops every `relay` entry whose host is `project_host`: from `mailboxes` at start
    /// and from every received mailbox update (an update left empty is ignored). It never opens or
    /// retries such a mailbox, so it asks for no project STUN or TURN either, and the set the baby
    /// sends to the parent leaves it out. Without a `project_host` it filters nothing.
    #[serde(default)]
    pub only_local: bool,
    /// The project server's host (`data/project-server.json`), lower-case DNS name, for
    /// `only_local`. `Link::new` rejects anything else (`InvalidProjectHost`).
    #[serde(default)]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub project_host: Option<String>,
    /// Baby: this parent pairing may manage the baby device (`parent-manager-role`). Off for a
    /// record that has no such field. Set only by the baby device's own switch (stored with the
    /// pairing, changed on a running link by `HubInput::SetManager`); no parent message touches it,
    /// no signal or data message carries it and it is not part of `Debug`.
    #[serde(default)]
    pub manager: bool,
    /// Baby: the device name this parent itself sent in its pin or proof, kept with the pairing so
    /// that a manager sees it for a device that is offline. Never the baby's local connection
    /// name; only shown to a manager, never logged and not part of `Debug`.
    #[serde(default)]
    pub parent_name: String,
    /// Baby: the name the baby unit's user saved or renamed for this parent device, empty when
    /// the user set none. It wins over `parent_name` in the child-state lines and is never
    /// overwritten by an announcement; changed on a running link by `HubInput::SetSavedName`.
    /// Stays on the baby device, not part of `Debug`.
    #[serde(default)]
    pub saved_name: String,
    /// Baby: this pairing was removed by a manager at this wall-clock second (Unix seconds); the
    /// link is a tombstone that only answers its parent with `places_removed` until it is
    /// delivered or older than 30 days (`parent-manager-role` D6). `None` for a saved pairing.
    #[serde(default)]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub removed_at_s: Option<u64>,
}

fn default_window_ms() -> u64 {
    20_000
}

fn default_audio_tail_ms() -> u64 {
    DEFAULT_AUDIO_TAIL_MS
}

fn default_true() -> bool {
    true
}
