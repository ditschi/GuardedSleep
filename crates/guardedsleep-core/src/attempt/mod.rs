//! One peer-connection lifetime (ADR-017 §2): DataChannel pairing proof, heartbeats and liveness.
//! An `Attempt` knows nothing about signaling membership and never retries; the owner (`Link`
//! or the legacy `Session`) creates a new attempt after this one is finished.
//!
//! The state lives here; the behaviour is split by what drives it: the descriptions
//! (`description`), `proof` (the pairing proof
//! and the DTLS check), the DataChannel (`transport`, `messages`, `heartbeat`) and the
//! audio-direction rule (`sdp`, `audio_scan`).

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

use std::collections::VecDeque;

use crate::pairing::Fingerprint;
use crate::protocol::DataMessage;
use crate::time::MonoMs;

mod audio_scan;
mod config;
mod description;
mod event;
mod heartbeat;
mod lifecycle;
mod messages;
mod opus_profile;
mod proof;
mod sdp;
mod transport;

#[cfg(test)]
mod tests;

pub(crate) use config::{AttemptConfig, DEFAULT_ATTEMPT_TIMEOUT_MS};
#[cfg(test)]
pub(crate) use description::SdpType;
pub(crate) use description::{Description, PeerDescription};
pub use event::AttemptEvent;
pub use opus_profile::apply_opus_profile;
pub use sdp::check_local_audio_lines;

/// What outgoing heartbeats are scheduled and filled with.
#[derive(Debug)]
struct HeartbeatState {
    seq: u64,
    next_at: MonoMs,
    rms: Option<f64>,
    loud: bool,
    active: bool,
    /// Our recent heartbeats, `(seq, sent at)`, oldest first; bounded by [`SENT_MEMORY`].
    sent: VecDeque<(u64, MonoMs)>,
    /// The peer's latest heartbeat that we have not acknowledged yet, `(seq, received at)`.
    to_ack: Option<(u64, MonoMs)>,
    /// The latest round-trip time from a peer `ack`, in milliseconds.
    last_rtt_ms: Option<u64>,
}

/// How many sent heartbeats are remembered to match an `ack` against (about 80 s at 5 s).
const SENT_MEMORY: usize = 16;

/// Where the attempt is in its life.
#[derive(Debug)]
struct Lifecycle {
    created_at: MonoMs,
    /// The time of the call in progress, so internal steps need not pass it along. Every public
    /// entry that can reach a step reading it (`verify`, the heartbeat, the timeouts) sets it
    /// first; a new entry must do the same.
    now: MonoMs,
    finished: bool,
    verified: bool,
    dc_open: bool,
    last_alive: MonoMs,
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
    local_fp: Option<Fingerprint>,
    /// Remote SDP fingerprint the proofs were computed over.
    remote_fp: Option<Fingerprint>,
    /// First DTLS certificate fingerprint reported by the platform.
    dtls_fp: Option<Fingerprint>,
}

#[derive(Debug)]
pub(crate) struct Attempt {
    cfg: AttemptConfig,
    life: Lifecycle,
    sdp: Descriptions,
    proof: ProofState,
    heartbeat: HeartbeatState,
}

impl Attempt {
    pub(crate) fn new(cfg: AttemptConfig, now: MonoMs) -> Self {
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
                next_at: MonoMs::new(0),
                rms: None,
                loud: false,
                active: false,
                sent: VecDeque::new(),
                to_ack: None,
                last_rtt_ms: None,
            },
        }
    }

    pub fn handle(&self) -> u32 {
        self.cfg.handle
    }
}
