//! What an attempt asks its owner to do.

use crate::protocol::{DataMessage, SignalPayload};

#[derive(Debug, Clone, PartialEq)]
pub enum AttemptEvent {
    /// A local SDP / ICE payload for the owner to address and relay.
    Signal(SignalPayload),
    /// Text to send on the DataChannel.
    SendData(String),
    /// Pairing proof verified; heartbeats and application messages are now trusted.
    Verified,
    /// A heartbeat of the verified peer echoed one of ours: the round-trip time of the DataChannel
    /// in milliseconds, without synchronised clocks. Comes right before the heartbeat's own
    /// `Message`.
    HeartbeatRtt { rtt_ms: u64 },
    /// Application message from the verified peer (never `pair_proof`).
    Message(DataMessage),
    /// The peer's proof did not match. The attempt is finished.
    Mismatch,
    /// The DTLS certificate fingerprint reported by the platform differs from the one in the
    /// remote SDP (or is malformed): a man in the middle terminates DTLS. Finished.
    DtlsMismatch,
    /// A verified attempt saw no DataChannel message for `liveness_ms`. Finished.
    LivenessLost,
    /// The attempt failed for the given diagnostic reason. Finished.
    Failed(String),
}
