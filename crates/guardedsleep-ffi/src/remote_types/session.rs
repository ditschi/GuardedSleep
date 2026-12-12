//! UniFFI declarations for the session and alarm tone types (see the parent module).

use guardedsleep_core::alarm_tone::{
    AlarmTone, AlarmToneDemo, AlarmToneDemoKind, TonePartial, ToneSegment,
};
use guardedsleep_core::protocol::{IceCandidate, Role};
use guardedsleep_core::session::{Action, Input, SessionConfig, SessionEvent, SessionState};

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
