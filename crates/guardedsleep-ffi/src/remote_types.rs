//! UniFFI declarations for the core types that cross the Kotlin/Swift boundary. The core carries no
//! binding attributes (ADR-020), so each type is declared again here with `#[uniffi::remote]`. The
//! field and variant lists must match the core definitions exactly; a mismatch fails to compile.
//! Docs: <https://mozilla.github.io/uniffi-rs/latest/proc_macro/index.html#the-uniffiremote-attribute>

use guardedsleep_core::alarm_tone::{
    AlarmTone, AlarmToneDemo, AlarmToneDemoKind, TonePartial, ToneSegment,
};
use guardedsleep_core::hub::{
    HubAction, HubConfig, HubEvent, HubInput, HubLinkState, HubLinkStatus, HubStatus, LinkId,
    LinkResume, ReleaseReason, TombstoneEnd,
};
use guardedsleep_core::ice::IceServer;
use guardedsleep_core::invite::InviteMailbox;
use guardedsleep_core::link::{
    AlertChannel, AlertPreset, AlertSetting, ChainToneKind, ChannelPlan, IceStats, LinkAction,
    LinkConfig, LinkEvent, LinkInput, LinkQuality, LinkState, LinkStatus, PauseEndReason,
    QualityCause, StartVolumeWord,
};
use guardedsleep_core::mailbox::MailboxKind;
use guardedsleep_core::output::OutputEvent;
use guardedsleep_core::pairing::ParentSecret;
use guardedsleep_core::protocol::{
    CandidateType, DeviceName, DeviceStatus, Dnd, IceCandidate, InviteRefusal, InviteText,
    ManageOutcome, ManagedPlace, NetworkType, OtherParent, PeerSilence, PlaybackResult, Ringer,
    Role, SilenceStatus, TalkAudible, TalkDenyReason, TalkStatus, Talker, UnitWarning,
};
use guardedsleep_core::session::{Action, Input, SessionConfig, SessionEvent, SessionState};
use guardedsleep_core::talk::{TalkEndReason, TalkLevel, TalkState};

#[uniffi::remote(Record)]
pub struct ChannelPlan {
    pub on: bool,
    pub delay_ms: u64,
}

#[uniffi::remote(Record)]
pub struct AlertSetting {
    pub vibration: ChannelPlan,
    pub sound: ChannelPlan,
}

#[uniffi::remote(Enum)]
pub enum AlertPreset {
    SoundAndVibration,
    VibrateFirst,
    ScreenAndSound,
    VibrateOnly,
    ScreenOnly,
}

#[uniffi::remote(Enum)]
pub enum PauseEndReason {
    Quiet,
    Duration,
    Manual,
    Undo,
    Breakthrough,
    LinkLoss,
}

#[uniffi::remote(Enum)]
pub enum StartVolumeWord {
    Fixed,
    NotWorking,
    Quiet,
    Normal,
    Loud,
    VeryLoud,
}

#[uniffi::remote(Enum)]
pub enum AlertChannel {
    Vibration,
    Sound,
}

#[uniffi::remote(Enum)]
pub enum Role {
    Baby,
    Parent,
}

#[uniffi::remote(Record)]
pub struct IceCandidate {
    pub candidate: String,
    pub sdp_mid: Option<String>,
    pub sdp_m_line_index: Option<u32>,
}

#[uniffi::remote(Record)]
pub struct IceServer {
    pub urls: Vec<String>,
    pub username: Option<String>,
    pub credential: Option<String>,
}

#[uniffi::remote(Enum)]
pub enum Ringer {
    Normal,
    Vibrate,
    Silent,
    Unknown,
}

#[uniffi::remote(Enum)]
pub enum Dnd {
    Off,
    AlarmsOnly,
    Priority,
    Total,
    Unknown,
}

/// The one silence value the parent sees (`peer_silence`).
#[uniffi::remote(Enum)]
pub enum SilenceStatus {
    Silent,
    ScreenMayLight,
    MayBuzz,
    MayRing,
    NoAccess,
    Unknown,
}

/// The parent's view of the baby's silence: the value and whether the baby is a browser.
#[uniffi::remote(Record)]
pub struct PeerSilence {
    pub status: SilenceStatus,
    pub web_client: bool,
}

/// Why a baby unit may stop monitoring reliably (mainly a web/laptop baby). Variant order is the
/// stable wire order.
#[uniffi::remote(Enum)]
pub enum UnitWarning {
    PageHidden,
    WakeLockOff,
    ResumedFromSleep,
    NotCharging,
    MicPermissionLost,
}

/// Whether the baby unit lets this parent talk (`device_status.talk`).
#[uniffi::remote(Enum)]
pub enum TalkStatus {
    On,
    Off,
    Muted,
    Unsupported,
}

/// Who talks to the child right now, from the recipient's point of view.
#[uniffi::remote(Enum)]
pub enum Talker {
    None,
    You,
    Other,
}

/// The other parent device of a baby hub, from this recipient's point of view.
#[uniffi::remote(Enum)]
pub enum OtherParent {
    None,
    Connected,
    Absent,
}

/// One saved parent device in a manager's list.
#[uniffi::remote(Record)]
pub struct ManagedPlace {
    pub id: u32,
    pub name: String,
    pub connected: bool,
    pub manager: bool,
    pub you: bool,
    pub removable: bool,
}

/// The baby unit's answer to a removal request.
#[uniffi::remote(Enum)]
pub enum ManageOutcome {
    Removed,
    OnlyBabyDevice,
    NoMoreChanges,
}

/// Why the baby unit made no invite.
#[uniffi::remote(Enum)]
pub enum InviteRefusal {
    NoMoreChanges,
    Busy,
    Full,
    Unavailable,
    Burned,
    Expired,
}

/// `uncertain` after three talks in a row that the playback check could not confirm.
#[uniffi::remote(Enum)]
pub enum TalkAudible {
    Ok,
    Uncertain,
}

/// The baby unit's playback check of one talk.
#[uniffi::remote(Enum)]
pub enum PlaybackResult {
    Heard,
    Unconfirmed,
    Unknown,
}

/// Why the baby unit denied a talk request.
#[uniffi::remote(Enum)]
pub enum TalkDenyReason {
    Off,
    Unsupported,
    Muted,
    Busy,
    Cooldown { retry_in_ms: u64 },
    Budget { retry_in_ms: u64 },
    Rate,
}

/// Talk-back volume of the baby unit in percent, a step from 10 to 70.
#[uniffi::remote(Record)]
pub struct TalkLevel {
    pub pct: u8,
}

/// Why a talk ended on the parent.
#[uniffi::remote(Enum)]
pub enum TalkEndReason {
    Released,
    Limit,
    NoAnswer,
    LinkLost,
    MicFailed,
    Alert,
    SwitchedOff,
    Stopped,
}

/// The talk state a parent UI shows.
#[uniffi::remote(Enum)]
pub enum TalkState {
    Requesting,
    Talking { until_ms: u64 },
    Ended { reason: TalkEndReason },
    Denied { reason: Option<TalkDenyReason> },
}

/// Coarse baby-phone state shown to the parent (ADR-018). Every field may be unknown (`None`).
#[uniffi::remote(Record)]
pub struct DeviceStatus {
    /// Rounded to 5 by [`DeviceStatus::normalized`].
    pub battery_pct: Option<u8>,
    pub charging: Option<bool>,
    pub ringer: Option<Ringer>,
    pub dnd: Option<Dnd>,
    pub alarms_allowed: Option<bool>,
    /// The app may control Do Not Disturb.
    pub dnd_access: Option<bool>,
    /// Our own silence rule is active.
    pub quiet_active: Option<bool>,
    /// Minutes until the next alarm clock, rounded to multiples of 15 and capped at
    /// [`MAX_NEXT_ALARM_MIN`].
    pub next_alarm_min: Option<u32>,
    /// The microphone delivered only digital silence for 30 s (set by the core, not the platform).
    pub mic_silent: Option<bool>,
    /// The baby's live noise-gate threshold (`MIN_NOISE_THRESHOLD..=MAX_NOISE_THRESHOLD`), set by the core.
    pub noise_threshold: Option<f64>,
    /// Reliability warnings reported by the baby platform; sorted and deduplicated by
    /// [`DeviceStatus::normalized`] and the parser, omitted on the wire when empty.
    pub unit_warnings: Vec<UnitWarning>,
    /// Talk-back as this recipient sees it (set by the core of the baby).
    pub talk: Option<TalkStatus>,
    /// Who talks right now, from this recipient's point of view (set by the core).
    pub talker: Option<Talker>,
    /// Noise detection is paused while a talk plays (set by the core).
    pub noise_paused: Option<bool>,
    /// Milliseconds until the next talk request can pass, while denied for the cooldown or budget.
    pub talk_retry_in_ms: Option<u64>,
    /// `uncertain` after three talks in a row that the playback check could not confirm.
    pub talk_audible: Option<TalkAudible>,
    /// The other parent device as this recipient sees it (set by the hub core).
    pub other_parent: Option<OtherParent>,
    /// Baby: the send rate in kbit/s measured while the baby was meant to send nothing.
    pub send_leak_kbps: Option<u32>,
    /// Baby: the kind of its local candidate (never an address).
    pub local_candidate: Option<CandidateType>,
    /// Baby: the type of its network.
    pub network: Option<NetworkType>,
    /// Baby: the microphone did not resume after a retry (set by the core).
    pub no_sound: Option<bool>,
    /// Baby hub: this pairing may manage saved parent devices (set by the core).
    pub manager: Option<bool>,
    /// Baby hub: manage changes done in this run (set by the core).
    pub manage_changes: Option<u8>,
}

#[uniffi::remote(Enum)]
pub enum CandidateType {
    Host,
    Srflx,
    Relay,
}

#[uniffi::remote(Enum)]
pub enum NetworkType {
    Wifi,
    Cellular,
    Other,
}

/// The platform's ICE statistics of the selected candidate pair, every 5 s.
#[uniffi::remote(Record)]
pub struct IceStats {
    pub rtt_ms: Option<u64>,
    pub consent_sent: u32,
    pub consent_received: u32,
    pub local_candidate_type: Option<CandidateType>,
    pub network: Option<NetworkType>,
}

/// How well the alert path works.
#[uniffi::remote(Enum)]
pub enum LinkQuality {
    Good,
    Slow { expected_delay_s: u32 },
    Poor,
}

/// What the platform can name as the likely reason (never an address).
#[uniffi::remote(Enum)]
pub enum QualityCause {
    MobileData,
    Relayed,
}

#[uniffi::remote(Record)]
pub struct LinkConfig {
    pub role: Role,
    /// Pairing PSK (base64url). The room id is derived from it.
    pub psk_b64url: String,
    /// 32 fresh random bytes for the in-core CSPRNG, drawn anew for every run (Android
    /// `SecureRandom`, web `crypto.getRandomValues`). Secret-class: never logged. `Link::new`
    /// fails without exactly 32 bytes, takes the bytes and wipes its copy. JSON form: 64 hex
    /// characters.
    pub seed: Vec<u8>,
    /// The PSK was verified successfully in an earlier run, so a mismatch is never terminal.
    pub paired_before: bool,
    pub connected_since_start: bool,
    /// 5000..=15000.
    pub heartbeat_interval_ms: u64,
    /// Escalation level 2 starts this long after the last sign of life.
    pub alarm_after_ms: u64,
    pub noise_threshold: f64,
    pub noise_hold_ms: u64,
    /// A link only becomes verified once the platform also reported the remote DTLS certificate
    /// fingerprint (`attempt_dtls_fingerprint`) and it matches the remote SDP. Defaults to `true`;
    /// switch off only for a platform that cannot read WebRTC certificate stats.
    pub require_dtls_fingerprint: bool,
    /// The parent secret persisted from `LinkEvent::ParentPinned` (baby: the pinned parent; parent:
    /// the secret drawn for this pairing, acknowledged or not). `None` before the first pairing.
    /// Secret-class: never logged; `Link::new` takes the bytes and wipes its copy.
    pub pinned_parent: Option<ParentSecret>,
    /// The first-pairing window as a Unix second (the invite expiry): the platform persists
    /// `ParentPinned::window_until_s` and passes it back here. Parent: the raw secret is sent only
    /// before it. Baby: `parent_pin` is accepted only before it (a baby that was never paired and
    /// has none accepts a first one). `None` after the acknowledgement or outside a first pairing.
    pub pin_window_until_s: Option<u64>,
    /// Parent: this device's name, sent to the baby over the verified DataChannel only (at most 64
    /// characters). Empty: no name.
    pub device_name: String,
    /// The pairing's mailbox set. Baby: also sent to the parent after each verification. Empty:
    /// none is sent.
    pub mailboxes: Vec<InviteMailbox>,
    /// Development builds only: accept loopback `l:` entries in a received mailbox update.
    pub allow_dev_loopback: bool,
    /// "Only same Wi-Fi or my own server": the core drops every relay mailbox whose host is
    /// `project_host` from the set at start and from received updates.
    pub only_local: bool,
    /// The project server's host (lower-case DNS name) for `only_local`; `None` filters nothing.
    pub project_host: Option<String>,
    /// Baby: this parent pairing may manage the baby device. Stays on the baby device.
    pub manager: bool,
    /// Baby: the device name the parent sent itself, kept with the pairing for a manager's list.
    pub parent_name: String,
    /// Baby: wall-clock second a manager removed this pairing; a tombstone answers `removed`.
    pub removed_at_s: Option<u64>,
}

/// The parent secret (32 bytes) as it crosses the boundary: in `LinkConfig::pinned_parent` and in
/// the one event that carries it. Never log it. The core derives one key per purpose from it with
/// HKDF-SHA256 and never uses the raw bytes as a key.
#[uniffi::remote(Record)]
pub struct ParentSecret {
    pub bytes: Vec<u8>,
}

/// One mailbox of an invite or of a mailbox update: its kind and the URL to open
/// (`wss://host[:port][/path]` for a relay, `ws://ip:port` for a LAN mailbox).
#[uniffi::remote(Record)]
pub struct InviteMailbox {
    pub kind: MailboxKind,
    pub url: String,
}

#[uniffi::remote(Enum)]
pub enum MailboxKind {
    /// Our signaling relay (`signaling-relay`).
    Relay,
    /// A LAN mailbox (`l:` in an invite).
    Lan,
}

#[uniffi::remote(Enum)]
pub enum ChainToneKind {
    Soft,
    Urgent,
}

#[uniffi::remote(Enum)]
pub enum LinkState {
    /// Started, never verified in this run.
    Connecting,
    Connected,
    Reconnecting,
    /// The peer announced a deliberate stop (ADR-017 §7); no escalation runs.
    PeerStopped,
    FailedNeedsUser,
    Stopped,
}

#[uniffi::remote(Record)]
pub struct LinkStatus {
    pub state: LinkState,
    /// Escalation level 0-3 while `connecting` / `reconnecting`, otherwise 0.
    pub level: u8,
    /// `failed_needs_user` key (see [`message_keys`]).
    pub key: Option<String>,
    /// Troubleshooter hint from level 2 (see [`message_keys`]).
    pub cause: Option<String>,
    /// Parent: sound and vibration of levels 2-3 are muted until this time.
    pub acknowledged_until: Option<u64>,
    /// Monotonic time (same clock as the inputs) of the last verified contact with the peer, so a
    /// UI can show "last contact N min ago". Set while `connecting` (after a first contact),
    /// `reconnecting` and `peer_stopped`; `None` while `connected` (the contact is "now", and a
    /// moving value would re-emit the status on every message) and before any contact.
    pub last_alive_ms: Option<u64>,
    /// Core-clock time the outage started: the last verified contact, or the run start before any
    /// contact. Set while `connecting` and `reconnecting`, otherwise `None`. Read-only, from stored
    /// times (never from `now`), so it stays constant within a level and adds no re-emission.
    pub down_since_ms: Option<u64>,
    /// Core-clock time the next escalation level starts, from the configured thresholds. `None`
    /// at level 3, while acknowledged, and outside `connecting` / `reconnecting`. Constant within
    /// a level, like `down_since_ms`.
    pub next_level_at_ms: Option<u64>,
}

#[uniffi::remote(Enum)]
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
    AcknowledgePeerStopped,
    KeepTrying,
    /// The platform's network changed or came back: retry immediately, reset the backoff.
    NetworkAvailable,
    /// The socket of mailbox `id` opened (the answer to `open_mailbox`).
    MailboxOpened {
        id: u32,
    },
    /// The socket of mailbox `id` closed or failed to open (`reason` is diagnostic, not a UI key).
    /// Also the answer to a refused `open_mailbox`.
    MailboxClosed {
        id: u32,
        reason: String,
    },
    /// One inbound frame of mailbox `id`. `bytes` is the WebSocket text frame (UTF-8): every
    /// mailbox kind speaks JSON text frames.
    MailboxFrame {
        id: u32,
        bytes: String,
    },
    /// Parent: service discovery found a possible LAN listener of the baby (an IP literal).
    LanCandidate {
        host: String,
        port: u16,
    },
    /// Baby: the LAN listener is up at this address (an IP literal), or has a new one.
    LanListener {
        host: String,
        port: u16,
    },
    /// Baby: the LAN listener stopped.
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
    /// The platform's ICE statistics of the live attempt, every 5 s.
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
    /// Parent: the alert setting (`rework-noise-alerting`, design "Core API sketch"). The display
    /// is always on and has no plan.
    SetAlertSetting {
        vibration: ChannelPlan,
        sound: ChannelPlan,
    },
    /// Parent: ask the baby for one synthetic alert.
    RequestProbe,
    /// Parent: the device setting "Adapt start volume to surroundings".
    SetAdaptStartVolume {
        enabled: bool,
    },
    /// Parent: the fixed start step, used without a usable measurement.
    SetFixedStartLevel {
        step: u8,
    },
    /// Parent: whether the microphone permission is granted.
    SetMicrophoneAllowed {
        allowed: bool,
    },
    /// Parent: whether the audio output is the phone speaker (default true).
    SetSpeakerRoute {
        speaker: bool,
    },
    /// Parent: claim the running noise event for this phone (`multi-parent-pairings`).
    ClaimNoise,
    RequestRejoin,
    /// Parent manager: ask the baby unit for its list of saved parent devices.
    RequestManageList,
    /// Parent manager: ask the baby unit to remove the saved parent device `id` of the last list.
    RemoveParentDevice {
        id: u32,
    },
    /// Parent manager: ask the baby unit for an invite for another parent device.
    RequestInvite,
    /// Parent manager: drop the open invite.
    CancelInvite,
    /// Parent manager: "Add" (`accept`) or "Not this device" for the waiting device.
    ConfirmInvite {
        accept: bool,
    },
    /// Baby hub: the permission of this pairing and the run's manage changes. The hub sends it.
    SetManageInfo {
        manager: bool,
        changes: u8,
    },
    /// Baby hub: what the hub knows of the other parent device. The hub sends it.
    SetOtherParent {
        state: OtherParent,
    },
    /// Parent: the answer to `measure_ambient`: the RMS of each 100 ms frame.
    AmbientFrames {
        values: Vec<f64>,
    },
    /// Parent: the measurement failed.
    AmbientUnavailable,
    /// Parent: pause noise alerts for `duration_ms` from now (the alert or the monitor). It
    /// acknowledges a running event. `undo_extended` asks for the longer Undo window (screen
    /// reader); the core picks the length.
    StartPause {
        duration_ms: u64,
        undo_extended: bool,
    },
    /// Parent: the banner picks a new duration, counted from now.
    ChangePause {
        duration_ms: u64,
    },
    /// Parent: end the pause at once (banner "End").
    EndPause,
    /// Parent: undo a pause that started with no running event, within the undo window.
    UndoPause,
    /// Parent: restore the pause of an earlier run after a restart: it ends at `until_ms` (the
    /// core's monotonic clock, converted by the platform from its stored wall time). A pause that
    /// is already over is not restored. `noise_seen` is the stored "noise occurred" flag.
    RestorePause {
        until_ms: u64,
        noise_seen: bool,
    },
    /// Parent: the soft alert after a pause that ended through quiet: on or off, and the window.
    SetSoftAlert {
        enabled: bool,
        window_ms: u64,
    },
    /// Parent: restore the soft window of an earlier run after a restart.
    RestoreSoftWindow {
        until_ms: u64,
    },
    /// Parent: the user reacted to the current noise event (Stop sound, Stop vibration). Listen
    /// and pause acknowledge through their own inputs.
    AcknowledgeNoise,
    /// Parent: ask the baby phone to go silent. There is no remote "off".
    RequestQuiet,
    /// Baby: result of `apply_quiet` (fresh phone state).
    QuietApplied {
        state: DeviceStatus,
    },
    /// Parent: the talk button went down (`pressed: true`) or up.
    SetTalk {
        pressed: bool,
    },
    /// Parent: the microphone is attached to the talk sender.
    TalkMicAttached,
    /// Parent: the microphone failed or its permission was revoked; the talk ends.
    TalkMicFailed,
    /// Parent: an alert sound or vibration is due; a running talk ends first.
    AlertPreemptsTalk,
    /// Baby: the chime of `play_talk_chime` ended.
    TalkChimeDone {
        attempt: u32,
    },
    /// Baby: the talk-back settings of this pairing (local only).
    SetTalkBack {
        enabled: bool,
        level: TalkLevel,
        chime: bool,
    },
    /// Baby: an adult opened the talk-back settings.
    TalkSettingsOpened,
    /// Baby: the platform cannot make a talk audible right now.
    SetTalkMuted {
        muted: bool,
    },
    /// Baby: the platform captures without echo cancellation.
    SetRawCapture {
        raw: bool,
    },
    /// Baby: the media layer received talk RTP on `attempt` outside a playback lease.
    TalkRtpOutsideGrant {
        attempt: u32,
    },
    /// Baby: RMS 0..1 of the incoming talk audio while it plays.
    TalkLevel {
        rms: f64,
    },
    Tick,
}

#[uniffi::remote(Enum)]
pub enum LinkAction {
    /// Open a socket for mailbox `id`. `url` empty: the platform's configured address for the kind.
    /// After `close_mailbox` the platform discards further events of that socket; a failed open is
    /// reported as `mailbox_closed`.
    OpenMailbox {
        id: u32,
        kind: MailboxKind,
        url: String,
    },
    /// Send one WebSocket text frame on mailbox `id`.
    MailboxSend {
        id: u32,
        frame: String,
    },
    CloseMailbox {
        id: u32,
    },
    CreateAttempt {
        attempt: u32,
        offerer: bool,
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
    ProbeTone {
        hz: u32,
        ms: u64,
        rms: f64,
    },
    /// Baby: switch the phone to silent (ringer / DND), then answer with `quiet_applied`.
    ApplyQuiet,
    /// Parent: attach (`enabled`) or detach and dispose the microphone on the talk sender.
    SetTalkMic {
        attempt: u32,
        enabled: bool,
    },
    /// Parent: mute (`ducked`) or resume the baby's audio while the button is held.
    SetPlaybackDucked {
        attempt: u32,
        ducked: bool,
    },
    /// Parent: measure the room for `window_ms`, answer with `ambient_frames`.
    MeasureAmbient {
        window_ms: u64,
    },
    /// Baby: play the talk chime at `level`, then report `talk_chime_done`.
    PlayTalkChime {
        attempt: u32,
        level: TalkLevel,
    },
    /// Baby: open (a lease that ends by itself at `until_ms`) or close the talk playback.
    SetTalkPlayback {
        attempt: u32,
        enabled: bool,
        level: TalkLevel,
        fade_in_ms: u64,
        until_ms: u64,
    },
    PersistConnected,
    ClearResume,
    Emit {
        event: LinkEvent,
    },
    /// Parent: a copy of an alert event for the user's own outputs, after the alert effects of
    /// the same input. Render it with `render_output_json` and the platform's wall clock.
    Output {
        event: OutputEvent,
    },
}

#[uniffi::remote(Enum)]
pub enum OutputEvent {
    NoiseAlertStarted {
        level: u8,
    },
    VolumeStep {
        step: u8,
        level: u8,
    },
    NoiseAlertEnded {
        reacted: bool,
    },
    /// The pause ends `in_ms` after the event.
    PauseStarted {
        in_ms: u64,
    },
    ConnectionAlarm {
        stage: u8,
    },
    BabyBatteryLow {
        percent: u8,
        critical: bool,
    },
    Test,
}

#[uniffi::remote(Enum)]
pub enum LinkEvent {
    /// Emitted whenever the status changes.
    Status {
        status: LinkStatus,
    },
    /// Parent: the four-digit check code the joining device shows.
    CheckCode {
        code: String,
    },
    /// Manager parent: the invite text the baby unit made (it holds the PSK: show once, never log).
    InviteOffered {
        invite: InviteText,
    },
    /// Manager parent: the baby unit refused or ended the invite.
    InviteRefused {
        reason: InviteRefusal,
    },
    /// Manager parent: a device proved the invite and waits for "Add".
    InviteJoined {
        name: DeviceName,
        check: String,
    },
    ChainTone {
        tone: ChainToneKind,
    },
    ChainPrompt,
    ConnectedChime,
    PlacesFull,
    RefusedPlacesFull,
    /// Parent: a verified removed notice ended the session; the pairing is deleted.
    Removed,
    /// Baby: a tombstone link answered its parent with the removed notice.
    RefusedRemoved,
    /// Escalation reached level 2: this must reach the user as an alarm. Once per outage.
    LinkLost {
        down_ms: u64,
    },
    /// Verified again after an outage that reached level 1 or higher.
    LinkRestored {
        down_ms: u64,
    },
    /// A peer with a wrong key tried to connect after a successful pairing (key in `message_keys`).
    SecurityWarning {
        key: String,
    },
    /// The peer stopped monitoring on purpose. Emitted once per stop.
    PeerStopped,
    AlarmAcknowledged {
        until_ms: u64,
    },
    /// The quality rating of the verified link changed.
    QualityChanged {
        quality: LinkQuality,
        cause: Option<QualityCause>,
    },
    /// Baby: the audio sender kept sending while quiet; shown once.
    QuietSendLeak {
        kbps: u32,
        mb_per_night: u32,
    },
    /// Parent: the baby unit's list of saved parent devices.
    ManagePlaces {
        places: Vec<ManagedPlace>,
        connected: u8,
        changes_left: u8,
    },
    /// Parent: the baby unit's answer to a removal request.
    ManageResult {
        id: u32,
        outcome: ManageOutcome,
    },
    /// Parent: noise alert from the baby.
    NoiseAlert {
        rms: f64,
        probe: bool,
        /// The event this alert belongs to (0 for a probe while no event runs).
        event_id: u64,
        /// An event was already running: no new full alert.
        continued: bool,
    },
    /// Parent: the noise event is over; `ended_ms` is the core's clock when it noticed.
    NoiseEnded {
        event_id: u64,
        last_loud_ms: u64,
        ended_ms: u64,
        reacted: bool,
    },
    /// Parent: a channel of the alert is due (vibration, sound); once per channel and event.
    AlertChannelDue {
        event_id: u64,
        channel: AlertChannel,
    },
    /// Parent: the warning tone plays now (every volume step until a reaction).
    AlertToneDue {
        event_id: u64,
        index: u8,
    },
    /// Parent: re-alert the notification (the wrist and other paired devices) at index 0 (alert
    /// start) and 1 to 4 (every 20 s) until a reaction or the event end; at most 5 per event
    /// (`add-watch-and-assistive-alerts` D0). The platform posts the notification again with
    /// alerting.
    NotificationRealertDue {
        event_id: u64,
        index: u8,
    },
    /// Parent: the audio continues at volume step `index` (0 to 4).
    AlertVolumeStep {
        event_id: u64,
        index: u8,
    },
    /// Parent: the local test alert decided its start volume; `word` is for the test sheet only.
    StartVolumeTested {
        event_id: u64,
        word: StartVolumeWord,
    },
    /// Parent: noise alerts are paused until `until_ms`; `undo_until_ms` is set only when no
    /// event was running (a pause from an alert has acknowledged it, so no Undo).
    PauseStarted {
        until_ms: u64,
        undo_until_ms: Option<u64>,
    },
    /// Parent: the banner changed the duration; the pause now ends at `until_ms`.
    PauseChanged {
        until_ms: u64,
    },
    /// Parent: the pause is over.
    PauseEnded {
        reason: PauseEndReason,
    },
    /// Parent: a new noise event starts; `soft` alerts add tone and audio only after loud time.
    NoiseAlertStarted {
        event_id: u64,
        soft: bool,
        test: bool,
    },
    /// Parent: a pause ended through quiet; the soft alert window is open until `until_ms`.
    SoftWindowOpened {
        until_ms: u64,
    },
    /// Parent: a pause closed the open soft alert window.
    SoftWindowClosed,
    PeerHeartbeat {
        seq: u64,
        rms: Option<f64>,
        active: bool,
    },
    PeerStatus {
        status: DeviceStatus,
    },
    /// Parent: `<15 %` and not charging, or `<5 %`; once per crossing.
    LowBattery {
        pct: u8,
        critical: bool,
    },
    ChargerUnplugged,
    /// Parent: noise the baby buffered while the link was down. Show `count` only if `complete`.
    MissedEvents {
        count: u32,
        max_rms: f64,
        complete: bool,
        down_ms: u64,
    },
    /// Baby: the core handed a noise event (not a probe) to a trusted link, at level `rms`. It
    /// does not mean the parent displayed it.
    NoiseAlertSent {
        rms: f64,
    },
    /// Baby: the noise gate in effect changed through `set_noise_gate`.
    NoiseGateChanged {
        threshold: f64,
        hold_ms: u64,
    },
    /// The listen intent was reset (outage of 60 s or more).
    ListenChanged {
        enabled: bool,
    },
    /// Parent: an after-talk listen runs until `until_ms` (core clock). Emitted at every release
    /// that starts or restarts it; never for a listen the parent chose (`talk-then-listen` D3).
    AfterTalkListenStarted {
        until_ms: u64,
    },
    /// Parent: the after-talk listen ran out. Not emitted for Stop or a deliberate listen.
    AfterTalkListenEnded,
    /// Diagnostic reason of a failed or ended attempt; not a UI key.
    Failed {
        reason: String,
    },
    /// Persist this secret (and `window_until_s`) next to the PSK, durably, **before executing any
    /// later action of the same output**: the parent's core emits it before the action that sends
    /// it, and again with every resend while the baby has not acknowledged it (`window_until_s` is
    /// then the first-pairing window). It is idempotent. The baby emits it once when it pins; the
    /// acknowledgement on the parent emits it with `window_until_s: None`. A baby counts the
    /// pairing as complete at this event, not when it connects. Pass both back as
    /// `LinkConfig::pinned_parent` / `pin_window_until_s`. The one event that carries a secret:
    /// never log it.
    ParentPinned {
        secret: ParentSecret,
        window_until_s: Option<u64>,
    },
    /// Baby: the parent device that is now trusted for this attempt, by the name it sent over the
    /// verified DataChannel. Empty if it sent none.
    ParentConnected {
        name: DeviceName,
    },
    /// Parent: the baby device acknowledged the secret at the first verification, by the name it
    /// sent over the verified DataChannel. Empty if it sent none.
    BabyConnected {
        name: DeviceName,
    },
    /// Parent: the baby sent its current mailbox set; replace the stored one.
    MailboxesUpdated {
        mailboxes: Vec<InviteMailbox>,
    },
    /// A calm hint appeared or went away: `clock_skew` or `recovery_path_unavailable`.
    Hint {
        key: String,
        active: bool,
    },
    /// Parent: the talk state for the UI.
    TalkChanged {
        state: TalkState,
    },
    /// Baby: a parent's voice plays (`active`) or stopped, with how long it played.
    TalkActive {
        active: bool,
        duration_ms: u64,
    },
    /// Noise detection is paused or runs again.
    NoisePaused {
        paused: bool,
    },
    /// Parent: the result of the baby unit's playback check.
    TalkPlayback {
        result: PlaybackResult,
    },
    /// Parent (claimer): the answer to `claim_noise`.
    NoiseClaimResult {
        event_id: u64,
        delivered: bool,
    },
    /// Parent (other phone): the other parent claimed the event on the hub clock.
    NoiseClaimedElsewhere {
        event_id: u64,
        since_ms: u64,
    },
    /// Parent (other phone): the claim expired or lapsed.
    NoiseClaimEnded {
        event_id: u64,
    },
}

#[uniffi::remote(Record)]
pub struct SessionConfig {
    pub role: Role,
    pub room_id: String,
    /// QR pairing PSK (base64url). `None` disables `pair_proof` (dev only).
    pub psk_b64url: Option<String>,
    pub heartbeat_interval_ms: u64,
    /// The session ends (parent: with `LinkLost`) when the verified peer sent no DataChannel
    /// message for this long.
    pub heartbeat_stale_ms: u64,
    pub pairing_timeout_ms: u64,
    pub noise_threshold: f64,
    pub noise_hold_ms: u64,
}

#[uniffi::remote(Enum)]
pub enum Input {
    SignalingOpen,
    SignalingMessage {
        text: String,
    },
    SignalingClosed,
    /// After the platform applied its own offer/answer via `setLocalDescription`.
    LocalDescription {
        sdp_type: String,
        sdp: String,
    },
    LocalIceCandidate {
        candidate: IceCandidate,
    },
    DataChannelOpen,
    DataChannelMessage {
        text: String,
    },
    DataChannelClosed,
    /// `RTCPeerConnectionState` as lowercase string (`connected`, `failed`, …).
    PeerConnectionState {
        state: String,
    },
    /// Baby: microphone RMS 0..1, sampled ~10 Hz.
    AudioLevel {
        rms: f64,
    },
    /// Parent: ask the baby unit to stream audio continuously.
    SetListen {
        enabled: bool,
    },
    /// Parent: ask the baby unit for one synthetic alert.
    RequestProbe,
    /// Timer tick; platforms call this at least every 500 ms.
    Tick,
    Close,
}

#[uniffi::remote(Enum)]
pub enum Action {
    SendSignaling { text: String },
    CreateOffer,
    SetRemoteDescription { sdp_type: String, sdp: String },
    CreateAnswer,
    AddIceCandidate { candidate: IceCandidate },
    SendData { text: String },
    SetMicEnabled { enabled: bool },
    Emit { event: SessionEvent },
    CloseTransport,
}

#[uniffi::remote(Enum)]
pub enum SessionState {
    Connecting,
    Joined,
    Connected,
    Verified,
    Failed,
    Closed,
}

#[uniffi::remote(Enum)]
pub enum SessionEvent {
    StateChanged {
        state: SessionState,
    },
    PairingVerified,
    Heartbeat {
        seq: u64,
        rms: Option<f64>,
        battery: Option<f64>,
    },
    NoiseAlert {
        rms: f64,
        probe: bool,
    },
    /// Parent: the baby unit is unreachable — this must reach the user as an alarm.
    LinkLost {
        reason: String,
    },
    Failed {
        reason: String,
    },
}

/// One sine component of a tone segment (`guardedsleep_core::alarm_tone`).
#[uniffi::remote(Record)]
pub struct TonePartial {
    pub freq_hz: f64,
    pub amplitude: f64,
}

/// A stretch of sound, or of silence when `partials` is empty.
#[uniffi::remote(Record)]
pub struct ToneSegment {
    pub partials: Vec<TonePartial>,
    pub ms: u32,
    pub fade_ms: u32,
}

/// A connection alarm tone: soft reminder and one cycle of the looping alarm.
#[uniffi::remote(Record)]
pub struct AlarmTone {
    pub id: String,
    pub soft: Vec<ToneSegment>,
    pub alarm: Vec<ToneSegment>,
}

/// Which sequence the tone picker plays.
#[uniffi::remote(Enum)]
pub enum AlarmToneDemoKind {
    Preview,
    Test,
}

/// What the picker plays: segments one after another, each partial scaled by `gain`.
#[uniffi::remote(Record)]
pub struct AlarmToneDemo {
    pub id: String,
    pub segments: Vec<ToneSegment>,
    pub gain: f64,
}

// A peer's device name crosses the boundary as a plain string (its `Debug` in the core redacts it).
// `remote`: the type lives in the core, which carries no binding attributes.
// The invite text crosses as a plain string (its `Debug` in the core prints only the length).
uniffi::custom_type!(InviteText, String, {
    remote,
    lower: |text| text.0,
    try_lift: |v| Ok(InviteText(v)),
});

uniffi::custom_type!(DeviceName, String, {
    remote,
    lower: |name| name.0,
    try_lift: |v| Ok(DeviceName(v)),
});

// ---- baby hub (`multi-parent-pairings`) -------------------------------------------------------

// A link id crosses the boundary as its `u8`.
// `remote`: the type lives in the core, which carries no binding attributes.
uniffi::custom_type!(LinkId, u8, {
    remote,
    lower: |id| id.0,
    try_lift: |v| Ok(LinkId(v)),
});

#[uniffi::remote(Record)]
pub struct HubConfig {
    pub links: Vec<LinkConfig>,
}

#[uniffi::remote(Enum)]
pub enum HubInput {
    Start {
        entropy: u64,
    },
    Stop,
    Tick,
    ReopenJoin,
    ForgetLink {
        link: LinkId,
    },
    OpenInvite {
        by: LinkId,
        config: LinkConfig,
        invite: InviteText,
    },
    SetManager {
        link: LinkId,
        manager: bool,
    },
    AudioLevel {
        rms: f64,
    },
    Shared {
        input: LinkInput,
    },
    Link {
        link: LinkId,
        input: LinkInput,
    },
}

#[uniffi::remote(Enum)]
pub enum HubAction {
    Link { link: LinkId, action: LinkAction },
    SetMic { link: LinkId, enabled: bool },
    Emit { event: HubEvent },
}

#[uniffi::remote(Enum)]
pub enum HubEvent {
    Status {
        status: HubStatus,
    },
    InviteNeeded {
        by: LinkId,
    },
    InviteOpened {
        link: LinkId,
    },
    InviteEnded {
        link: LinkId,
        added: bool,
    },
    LinkReleased {
        link: LinkId,
        reason: Option<ReleaseReason>,
    },
    LinkForgotten {
        link: LinkId,
    },
    ParentRemoved {
        link: LinkId,
    },
    TombstoneKept {
        link: LinkId,
        removed_at_s: u64,
    },
    TombstoneEnded {
        link: LinkId,
        reason: TombstoneEnd,
    },
    ForgetRefused {
        link: LinkId,
    },
    Resume {
        links: Vec<LinkResume>,
    },
}

#[uniffi::remote(Record)]
pub struct LinkResume {
    pub in_grace: bool,
    pub trusted_in_session: bool,
}

#[uniffi::remote(Enum)]
pub enum ReleaseReason {
    PlacesFull,
}

#[uniffi::remote(Enum)]
pub enum TombstoneEnd {
    Delivered,
    Expired,
    Dropped,
}

#[uniffi::remote(Enum)]
pub enum HubLinkState {
    Stopped,
    Waiting,
    Connected,
    Recovering,
    PeerStopped,
    Failed,
    Released,
    NeedsPairAgain,
}

#[uniffi::remote(Record)]
pub struct HubLinkStatus {
    pub link: LinkId,
    pub state: HubLinkState,
    pub manager: bool,
}

#[uniffi::remote(Record)]
pub struct HubStatus {
    pub connected: u8,
    pub total: u8,
    pub links: Vec<HubLinkStatus>,
}
