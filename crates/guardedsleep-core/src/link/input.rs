//! What the platform feeds into the link.

use serde::{Deserialize, Serialize};

use crate::mailbox::MailboxId;
use crate::protocol::{DeviceStatus, IceCandidate};
use crate::talk::TalkLevel;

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
    SetNoiseGate {
        threshold: f64,
        hold_ms: u64,
    },
    /// Parent: stream audio continuously.
    SetListen {
        enabled: bool,
    },
    /// Parent: ask the baby for one synthetic alert.
    RequestProbe,
    /// Parent: suppress noise alerts until `until_ms` (same monotonic clock); `None` clears.
    SetSnooze {
        until_ms: Option<u64>,
    },
    /// Parent: the delay after which a noise event nobody acknowledged raises `noise_escalated`;
    /// `None` (or a delay under 1 s) switches the timer off. The core does not know why the
    /// platform sets it. A delay set in the middle of an event counts from that moment.
    SetNoiseEscalation {
        after_ms: Option<u64>,
    },
    /// Parent: the user reacted to the current noise event (Stop sound, Stop vibration). Listen
    /// and snooze acknowledge through their own inputs.
    AcknowledgeNoise,
    /// Parent: ask the baby phone to go silent. There is no remote "off".
    RequestQuiet,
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

impl LinkInput {
    /// The baby platform's talk-back settings: local to the platform, kept across `stop` and
    /// accepted before `start`.
    pub(super) fn is_talk_setting(&self) -> bool {
        matches!(
            self,
            LinkInput::SetTalkBack { .. }
                | LinkInput::SetTalkMuted { .. }
                | LinkInput::SetRawCapture { .. }
        )
    }
}
