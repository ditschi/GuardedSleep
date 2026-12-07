//! Single-shot session: one signaling join plus exactly one peer-connection `Attempt`. It is the
//! thin legacy wrapper kept for the Android PoC and the characterization vectors; recovery,
//! supervision and escalation live in [`crate::link::Link`]. The platform owns sockets, timers,
//! WebRTC and audio; it feeds [`Input`]s (with a monotonic millisecond timestamp) into
//! [`Session::handle`] and executes the returned [`Action`]s.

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

use serde::{Deserialize, Serialize};

use crate::attempt::Attempt;
use crate::noise::NoiseGate;
use crate::protocol::{IceCandidate, Role};
use crate::time::MonoMs;

mod attempt_events;
mod audio;
mod build;
mod config;
mod error;
mod handle;
mod lifecycle;
mod output;
mod signaling;

#[cfg(test)]
mod tests;

pub use output::{SessionEvent, SessionState};

// The public types of the session stay in this file: they keep the paths `session::Input`,
// `session::Action`, `session::SessionConfig` and `session::ConfigError` in the API snapshots of
// the bindings. Their impls live in the submodules.

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    InvalidRoomId,
    InvalidPsk,
    InvalidTiming,
    InvalidSeed,
    InvalidParentSecret,
    InvalidProjectHost,
    /// A baby hub needs one or two distinct baby pairings.
    InvalidHub,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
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

/// What the microphone is enabled for: the parent listening, or the baby's noise gate.
struct Mic {
    parent_listen: bool,
    noise_streaming: bool,
    enabled: bool,
    gate: NoiseGate,
}

/// Where the signaling join stands.
struct Signaling {
    joined: bool,
    remote_peer: Option<String>,
}

pub struct Session {
    cfg: SessionConfig,
    attempt: Attempt,
    /// The time of the input in progress, so internal steps need not pass it along. `handle` sets
    /// it before anything else runs; every step that reads it runs below `handle`.
    now: MonoMs,
    finished: bool,
    link_lost: bool,
    signaling: Signaling,
    mic: Mic,
}

impl Session {
    pub fn is_verified(&self) -> bool {
        self.attempt.is_verified()
    }
}
