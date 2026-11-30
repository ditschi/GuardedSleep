//! The settings of one attempt.

use crate::protocol::Role;
use crate::time::DurationMs;

/// An attempt that is not verified within this time is abandoned (ADR-017 §6).
pub const DEFAULT_ATTEMPT_TIMEOUT_MS: u64 = 20_000;

#[derive(Clone)]
pub(crate) struct AttemptConfig {
    pub role: Role,
    /// `None` is the development bypass of the legacy `Session`; a `Link` always has a PSK.
    pub psk: Option<Vec<u8>>,
    pub room: String,
    pub handle: u32,
    pub own_aid: String,
    /// Pre-agreed remote `aid` (from `request_offer`); otherwise learned from the first SDP.
    pub remote_aid: Option<String>,
    /// Baby: the `request_offer` id this attempt answers; echoed as `re` in the offer.
    pub reply_to: Option<String>,
    pub heartbeat_interval: DurationMs,
    pub liveness: DurationMs,
    pub attempt_timeout: DurationMs,
    /// Check the audio directions of every local description and (baby) of the accepted remote
    /// answer: two audio m-lines, the monitoring line first and the talk line second (see
    /// [`check_local_audio_lines`](super::check_local_audio_lines)). The legacy `Session` has no
    /// talk line and sets this to `false`.
    pub check_audio_directions: bool,
    /// Verification additionally needs the platform to report the remote DTLS certificate
    /// fingerprint (`on_dtls_fingerprint`) and it must equal the remote SDP fingerprint the proof
    /// was computed over. The legacy `Session` has no such report and sets this to `false`.
    pub require_dtls_fingerprint: bool,
}

// Hand-written so the PSK can never reach a log through `{:?}` (also via `Attempt`'s Debug).
impl std::fmt::Debug for AttemptConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AttemptConfig")
            .field("role", &self.role)
            .field("psk", &self.psk.as_ref().map(|_| "<redacted>"))
            .field("room", &self.room)
            .field("handle", &self.handle)
            .field("own_aid", &self.own_aid)
            .field("remote_aid", &self.remote_aid)
            .field("reply_to", &self.reply_to)
            .field("heartbeat_interval", &self.heartbeat_interval)
            .field("liveness", &self.liveness)
            .field("attempt_timeout", &self.attempt_timeout)
            .field("check_audio_directions", &self.check_audio_directions)
            .field("require_dtls_fingerprint", &self.require_dtls_fingerprint)
            .finish()
    }
}
