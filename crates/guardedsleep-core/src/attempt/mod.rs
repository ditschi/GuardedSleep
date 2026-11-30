//! One peer-connection lifetime (ADR-017 §2): DataChannel pairing proof, heartbeats and liveness.
//! An [`Attempt`] knows nothing about signaling membership and never retries; the owner (`Link`
//! or the legacy `Session`) creates a new attempt after this one is finished.
//!
//! The state lives here; the behaviour is split by what drives it: the descriptions
//! ([`local_description`], [`remote_description`], [`negotiation`]), [`proof`] (the pairing proof
//! and the DTLS check), the DataChannel ([`transport`], [`messages`], [`heartbeat`]) and the
//! audio-direction rule ([`sdp`], [`audio_scan`]).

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

use crate::protocol::{DataMessage, Role};

mod audio_scan;
mod config;
mod event;
mod heartbeat;
mod lifecycle;
mod local_description;
mod messages;
mod negotiation;
mod proof;
mod remote_description;
mod sdp;
mod transport;

#[cfg(test)]
mod tests;

pub use config::{AttemptConfig, DEFAULT_ATTEMPT_TIMEOUT_MS};
pub use event::AttemptEvent;
pub use sdp::check_local_audio_lines;

/// What outgoing heartbeats are scheduled and filled with.
#[derive(Debug)]
struct HeartbeatState {
    seq: u64,
    next_at: u64,
    rms: Option<f64>,
    loud: bool,
}

/// Where the attempt is in its life.
#[derive(Debug)]
struct Lifecycle {
    created_at: u64,
    /// The time of the call being handled, so internal steps need not pass it along.
    now: u64,
    finished: bool,
    verified: bool,
    dc_open: bool,
    last_alive: u64,
}

/// The two descriptions of the negotiation.
#[derive(Debug)]
struct Descriptions {
    local: Option<String>,
    remote: Option<String>,
    remote_aid: Option<String>,
    /// Baby: the accepted remote answer's talk line is `sendonly` (the parent can talk on this
    /// attempt). `None` until an answer was read, and when the direction check is off.
    talk_line: Option<bool>,
}

/// The pairing proof exchange and the DTLS check that completes it.
#[derive(Debug)]
struct ProofState {
    sent: bool,
    matched: bool,
    expected_peer_mac: Option<String>,
    early_peer_mac: Option<String>,
    /// Baby: a parent proof or secret that arrived before the attempt verified.
    early_parent: Option<DataMessage>,
    /// Our own SDP fingerprint the proofs were computed over.
    local_fp: Option<String>,
    /// Remote SDP fingerprint the proofs were computed over.
    remote_fp: Option<String>,
    /// First DTLS certificate fingerprint reported by the platform (normalized).
    dtls_fp: Option<String>,
}

#[derive(Debug)]
pub struct Attempt {
    cfg: AttemptConfig,
    life: Lifecycle,
    sdp: Descriptions,
    proof: ProofState,
    heartbeat: HeartbeatState,
}

impl Attempt {
    pub fn new(cfg: AttemptConfig, now: u64) -> Self {
        let remote_aid = cfg.remote_aid.clone();
        Self {
            cfg,
            life: Lifecycle {
                created_at: now,
                now,
                finished: false,
                verified: false,
                dc_open: false,
                last_alive: now,
            },
            sdp: Descriptions {
                local: None,
                remote: None,
                remote_aid,
                talk_line: None,
            },
            proof: ProofState {
                sent: false,
                matched: false,
                expected_peer_mac: None,
                early_peer_mac: None,
                early_parent: None,
                local_fp: None,
                remote_fp: None,
                dtls_fp: None,
            },
            heartbeat: HeartbeatState {
                seq: 0,
                next_at: 0,
                rms: None,
                loud: false,
            },
        }
    }

    pub fn handle(&self) -> u32 {
        self.cfg.handle
    }

    pub fn role(&self) -> Role {
        self.cfg.role
    }

    pub fn own_aid(&self) -> &str {
        &self.cfg.own_aid
    }
}
