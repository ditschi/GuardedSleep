//! Creating a session: validating its configuration and setting up its attempt.

use super::{Mic, Session, SessionConfig, Signaling};
use crate::attempt::{Attempt, AttemptConfig};
use crate::noise::{GateParams, NoiseGate};
use crate::pairing::decode_psk;
use crate::protocol::{Role, valid_room_id};
use crate::time::{DurationMs, MonoMs};

use super::ConfigError;

/// The attempt id of a session: derived from the room, never random.
pub(super) fn session_aid(role: Role, room_id: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(format!("gs-session-aid|{}|{room_id}", role.as_str()));
    digest.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// A zero interval or timeout would never fire.
fn has_zero_timing(cfg: &SessionConfig) -> bool {
    let zero_interval = cfg.heartbeat_interval_ms == 0 || cfg.heartbeat_stale_ms == 0;
    zero_interval || cfg.pairing_timeout_ms == 0
}

/// The decoded PSK (`None` is the development bypass), or why the configuration is refused.
fn validate(cfg: &SessionConfig) -> Result<Option<Vec<u8>>, ConfigError> {
    if !valid_room_id(&cfg.room_id) {
        return Err(ConfigError::InvalidRoomId);
    }
    let psk = match &cfg.psk_b64url {
        None => None,
        Some(s) => Some(
            decode_psk(s)
                .filter(|k| !k.is_empty())
                .ok_or(ConfigError::InvalidPsk)?,
        ),
    };
    if has_zero_timing(cfg) {
        return Err(ConfigError::InvalidTiming);
    }
    Ok(psk)
}

fn attempt_config(cfg: &SessionConfig, psk: Option<Vec<u8>>) -> AttemptConfig {
    AttemptConfig {
        role: cfg.role,
        psk,
        room: cfg.room_id.clone(),
        handle: 0,
        own_aid: session_aid(cfg.role, &cfg.room_id),
        remote_aid: None,
        reply_to: None,
        heartbeat_interval: DurationMs::new(cfg.heartbeat_interval_ms),
        liveness: DurationMs::new(cfg.heartbeat_stale_ms),
        attempt_timeout: DurationMs::new(cfg.pairing_timeout_ms),
        check_audio_directions: false,
        require_dtls_fingerprint: false,
    }
}

impl Session {
    pub fn new(cfg: SessionConfig) -> Result<Self, ConfigError> {
        let psk = validate(&cfg)?;
        let attempt = Attempt::new(attempt_config(&cfg, psk), MonoMs::new(0));
        let gate = NoiseGate::new(GateParams {
            threshold: cfg.noise_threshold,
            hold: DurationMs::new(cfg.noise_hold_ms),
            window: crate::noise::DEFAULT_WINDOW,
        });
        Ok(Self {
            cfg,
            attempt,
            now: MonoMs::new(0),
            finished: false,
            link_lost: false,
            signaling: Signaling {
                joined: false,
                remote_peer: None,
            },
            mic: Mic {
                parent_listen: false,
                noise_streaming: false,
                enabled: false,
                gate,
            },
        })
    }
}
