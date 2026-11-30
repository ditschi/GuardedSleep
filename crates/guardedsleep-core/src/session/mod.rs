//! Single-shot session: one signaling join plus exactly one peer-connection [`Attempt`]. It is the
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

use crate::attempt::Attempt;
use crate::noise::NoiseGate;

mod attempt_events;
mod audio;
mod build;
mod config;
mod error;
mod handle;
mod input;
mod lifecycle;
mod output;
mod signaling;

#[cfg(test)]
mod tests;

pub use config::SessionConfig;
pub use error::ConfigError;
pub use input::Input;
pub use output::{Action, SessionEvent, SessionState};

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
    /// The time of the input being handled, so internal steps need not pass it along.
    now_ms: u64,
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
