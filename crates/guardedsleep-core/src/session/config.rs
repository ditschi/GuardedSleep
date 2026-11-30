//! The settings of a session.

use super::SessionConfig;
use crate::protocol::Role;

// Hand-written so the PSK can never reach a log through `{:?}`.
impl std::fmt::Debug for SessionConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionConfig")
            .field("role", &self.role)
            .field("room_id", &self.room_id)
            .field(
                "psk_b64url",
                &self.psk_b64url.as_ref().map(|_| "<redacted>"),
            )
            .field("heartbeat_interval_ms", &self.heartbeat_interval_ms)
            .field("heartbeat_stale_ms", &self.heartbeat_stale_ms)
            .field("pairing_timeout_ms", &self.pairing_timeout_ms)
            .field("noise_threshold", &self.noise_threshold)
            .field("noise_hold_ms", &self.noise_hold_ms)
            .finish()
    }
}

impl SessionConfig {
    /// Defaults: 10 s heartbeat, 50 s liveness, 15 s attempt timeout.
    pub fn with_defaults(role: Role, room_id: String, psk_b64url: Option<String>) -> Self {
        Self {
            role,
            room_id,
            psk_b64url,
            heartbeat_interval_ms: 10_000,
            heartbeat_stale_ms: 50_000,
            pairing_timeout_ms: 15_000,
            noise_threshold: 0.12,
            noise_hold_ms: 800,
        }
    }
}
