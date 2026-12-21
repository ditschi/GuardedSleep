//! `LinkConfig`: what a platform hands the link at construction, and its validation.

use super::LinkConfig;
use super::constants::{LEVEL3_MS, MAX_HEARTBEAT_MS, MIN_HEARTBEAT_MS, PSK_LEN};
use crate::invite::is_hostname;
use crate::noise::{
    MAX_NOISE_HOLD_MS, MAX_NOISE_THRESHOLD, MIN_NOISE_HOLD_MS, MIN_NOISE_THRESHOLD,
};
use crate::pairing::{PARENT_SECRET_LEN, decode_psk};
use crate::protocol::Role;
use crate::session::ConfigError;

/// Length of [`LinkConfig::seed`].
pub const SEED_LEN: usize = 32;

/// The seed travels as 64 lowercase hex characters in JSON (config of the wasm binding and
/// simulation traces); UniFFI sees plain bytes.
pub(super) mod seed_hex {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    use zeroize::Zeroizing;

    pub fn serialize<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
        // The hex text is the seed too: wipe it when done.
        let mut out = Zeroizing::new(String::with_capacity(bytes.len() * 2));
        for b in bytes {
            out.push(char::from_digit(u32::from(b >> 4), 16).unwrap_or('0'));
            out.push(char::from_digit(u32::from(b & 0xf), 16).unwrap_or('0'));
        }
        s.serialize_str(&out)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let text = Zeroizing::new(String::deserialize(d)?);
        let bytes: Option<Vec<u8>> = text.as_bytes().chunks(2).map(byte_of_pair).collect();
        bytes.ok_or_else(|| D::Error::custom("seed must be hex"))
    }

    /// The byte of two hex digits; `None` for an odd tail or a character that is no digit.
    fn byte_of_pair(pair: &[u8]) -> Option<u8> {
        let &[hi, lo] = pair else {
            return None;
        };
        Some((nibble(hi)? << 4) | nibble(lo)?)
    }

    fn nibble(c: u8) -> Option<u8> {
        char::from(c)
            .to_digit(16)
            .and_then(|v| u8::try_from(v).ok())
    }
}

// Hand-written so the PSK and the seed can never reach a log through `{:?}`.
impl std::fmt::Debug for LinkConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LinkConfig")
            .field("role", &self.role)
            .field("psk_b64url", &"<redacted>")
            .field("seed", &"<redacted>")
            .field("paired_before", &self.paired_before)
            .field("connected_since_start", &self.connected_since_start)
            .field("heartbeat_interval_ms", &self.heartbeat_interval_ms)
            .field("alarm_after_ms", &self.alarm_after_ms)
            .field("noise_threshold", &self.noise_threshold)
            .field("noise_hold_ms", &self.noise_hold_ms)
            .field("window_ms", &self.window_ms)
            .field("audio_tail_ms", &self.audio_tail_ms)
            .field("require_dtls_fingerprint", &self.require_dtls_fingerprint)
            .field(
                "pinned_parent",
                &self.pinned_parent.as_ref().map(|_| "<redacted>"),
            )
            .field("pin_window_until_s", &self.pin_window_until_s)
            .field(
                "device_name",
                &format_args!("<{} chars>", self.device_name.chars().count()),
            )
            .field("mailboxes", &self.mailboxes)
            .field("allow_dev_loopback", &self.allow_dev_loopback)
            .field("only_local", &self.only_local)
            .field("project_host", &self.project_host)
            .finish()
    }
}

impl LinkConfig {
    /// `seed` is the 32 fresh random bytes of [`LinkConfig::seed`]; `Link::new` rejects any other
    /// length.
    pub fn with_defaults(role: Role, psk_b64url: String, seed: &[u8]) -> Self {
        Self {
            role,
            psk_b64url,
            seed: seed.to_vec(),
            paired_before: false,
            connected_since_start: false,
            heartbeat_interval_ms: 5_000,
            alarm_after_ms: 60_000,
            noise_threshold: 0.12,
            noise_hold_ms: 5_000,
            window_ms: 20_000,
            audio_tail_ms: super::constants::DEFAULT_AUDIO_TAIL_MS,
            require_dtls_fingerprint: true,
            pinned_parent: None,
            pin_window_until_s: None,
            device_name: String::new(),
            mailboxes: Vec::new(),
            allow_dev_loopback: false,
            only_local: false,
            project_host: None,
            manager: false,
            parent_name: String::new(),
            saved_name: String::new(),
            removed_at_s: None,
        }
    }

    /// `2 * interval + 5 s` (ADR-017 §5).
    pub fn liveness_ms(&self) -> u64 {
        2 * self.heartbeat_interval_ms + 5_000
    }

    pub(super) fn validate(&self) -> Result<Vec<u8>, ConfigError> {
        let psk = decode_psk(&self.psk_b64url)
            .filter(|k| k.len() == PSK_LEN)
            .ok_or(ConfigError::InvalidPsk)?;
        self.validate_timing()?;
        self.validate_noise_threshold()?;
        self.validate_noise_hold()?;
        self.validate_pinned_parent()?;
        self.validate_project_host()?;
        Ok(psk)
    }

    fn validate_timing(&self) -> Result<(), ConfigError> {
        if !(MIN_HEARTBEAT_MS..=MAX_HEARTBEAT_MS).contains(&self.heartbeat_interval_ms) {
            return Err(ConfigError::InvalidTiming);
        }
        // Loss must be detected at least 20 s before the alarm level, and the alarm must precede
        // the audible level 3.
        let alarm_window = (self.liveness_ms() + 20_000)..LEVEL3_MS;
        if alarm_window.contains(&self.alarm_after_ms) {
            Ok(())
        } else {
            Err(ConfigError::InvalidTiming)
        }
    }

    /// Defense in depth: a NaN or out-of-range threshold would silence (or constantly raise) the
    /// noise alert; `contains` is false for NaN. Same range as `set_noise_gate`. Reuses `InvalidTiming`
    /// so the binding surface (an exhaustive enum on both platforms) stays unchanged.
    fn validate_noise_threshold(&self) -> Result<(), ConfigError> {
        if (MIN_NOISE_THRESHOLD..=MAX_NOISE_THRESHOLD).contains(&self.noise_threshold) {
            Ok(())
        } else {
            Err(ConfigError::InvalidTiming)
        }
    }

    /// The hold keeps the gate loud after a sound; zero would end every sound at once and a huge
    /// value would hold the alarm for hours. Same range as `set_noise_gate`; reuses `InvalidTiming`
    /// like the threshold check.
    fn validate_noise_hold(&self) -> Result<(), ConfigError> {
        if (MIN_NOISE_HOLD_MS..=MAX_NOISE_HOLD_MS).contains(&self.noise_hold_ms) {
            Ok(())
        } else {
            Err(ConfigError::InvalidTiming)
        }
    }

    fn validate_pinned_parent(&self) -> Result<(), ConfigError> {
        match &self.pinned_parent {
            Some(p) if p.bytes.len() != PARENT_SECRET_LEN => Err(ConfigError::InvalidParentSecret),
            _ => Ok(()),
        }
    }

    fn validate_project_host(&self) -> Result<(), ConfigError> {
        match &self.project_host {
            Some(h) if !is_lower_case_hostname(h) => Err(ConfigError::InvalidProjectHost),
            _ => Ok(()),
        }
    }
}

fn is_lower_case_hostname(host: &str) -> bool {
    is_hostname(host) && !host.bytes().any(|b| b.is_ascii_uppercase())
}
