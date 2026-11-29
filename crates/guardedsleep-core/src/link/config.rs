//! `LinkConfig`: what a platform hands the link at construction, and its validation.

use serde::{Deserialize, Serialize};

use super::constants::{LEVEL3_MS, MAX_HEARTBEAT_MS, MIN_HEARTBEAT_MS, PSK_LEN};
use crate::invite::{InviteMailbox, is_hostname};
use crate::pairing::{PARENT_SECRET_LEN, ParentSecret, decode_psk};
use crate::protocol::Role;
use crate::session::ConfigError;

/// Length of [`LinkConfig::seed`].
pub const SEED_LEN: usize = 32;

/// The seed travels as 64 lowercase hex characters in JSON (config of the wasm binding and
/// simulation traces); UniFFI sees plain bytes.
mod seed_hex {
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

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct LinkConfig {
    pub role: Role,
    /// Pairing PSK (base64url). The room id is derived from it.
    pub psk_b64url: String,
    /// 32 fresh random bytes for the in-core CSPRNG (envelope nonces, session nonces, parent
    /// secret). The platform draws a new seed for every run (Android `SecureRandom`, web
    /// `crypto.getRandomValues`); reusing one would repeat nonces under a long-lived key.
    /// Secret-class: never logged. `Link::new` fails without exactly 32 bytes, takes the bytes
    /// and wipes its copy. JSON form: 64 hex characters.
    #[serde(with = "seed_hex")]
    #[cfg_attr(feature = "tsify", tsify(type = "string"))]
    pub seed: Vec<u8>,
    /// The PSK was verified successfully in an earlier run, so a mismatch is never terminal.
    #[serde(default)]
    pub paired_before: bool,
    /// 5000..=15000.
    pub heartbeat_interval_ms: u64,
    /// Escalation level 2 starts this long after the last sign of life.
    pub alarm_after_ms: u64,
    pub noise_threshold: f64,
    pub noise_hold_ms: u64,
    /// A link only becomes verified once the platform also reported the remote DTLS certificate
    /// fingerprint (`attempt_dtls_fingerprint`) and it matches the remote SDP. Defaults to `true`;
    /// switch off only for a platform that cannot read WebRTC certificate stats.
    #[serde(default = "default_true")]
    pub require_dtls_fingerprint: bool,
    /// The parent secret the platform persisted from the last [`LinkEvent::ParentPinned`] (baby:
    /// the pinned parent; parent: the secret it drew, acknowledged or not). `None` before the first
    /// pairing. Secret-class: never logged; `Link::new` takes the bytes and wipes its copy. JSON
    /// form: 64 hex characters.
    #[serde(default)]
    #[cfg_attr(feature = "tsify", tsify(optional, type = "string"))]
    pub pinned_parent: Option<ParentSecret>,
    /// The end of the first-pairing window in Unix seconds: the expiry of the invite. Parent:
    /// the raw secret is sent only before it (give the parsed invite's expiry on the first run and
    /// the last `window_until_s` of `ParentPinned` on later runs; `None` after the baby
    /// acknowledged, so the parent only proves). Baby: `parent_pin` is accepted only before it;
    /// with `None` a baby that was paired before accepts no first parent at all.
    #[serde(default)]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub pin_window_until_s: Option<u64>,
    /// Parent: this device's name, sent to the baby over the verified DataChannel only (at most 64
    /// characters, control characters removed). Empty: no name. Never a fingerprint or an id.
    #[serde(default)]
    pub device_name: String,
    /// The pairing's mailbox set: every `relay` and `lan` entry is one relay mailbox the core opens
    /// at that address. Baby: the set is also sent to the parent after each verification (the
    /// mailbox update); empty: none is sent.
    #[serde(default)]
    pub mailboxes: Vec<InviteMailbox>,
    /// Development builds only: accept loopback `l:` entries in a received mailbox update, like
    /// `parse_invite`'s flag of the same name.
    #[serde(default)]
    pub allow_dev_loopback: bool,
    /// "Only same Wi-Fi or my own server" (`alpha-connection-model` design section 8). With it on
    /// the core drops every `relay` entry whose host is `project_host`: from `mailboxes` at start
    /// and from every received mailbox update (an update left empty is ignored). It never opens or
    /// retries such a mailbox, so it asks for no project STUN or TURN either, and the set the baby
    /// sends to the parent leaves it out. Without a `project_host` it filters nothing.
    #[serde(default)]
    pub only_local: bool,
    /// The project server's host (`data/project-server.json`), lower-case DNS name, for
    /// `only_local`. `Link::new` rejects anything else (`InvalidProjectHost`).
    #[serde(default)]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub project_host: Option<String>,
}

fn default_true() -> bool {
    true
}

// Hand-written so the PSK and the seed can never reach a log through `{:?}`.
impl std::fmt::Debug for LinkConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LinkConfig")
            .field("role", &self.role)
            .field("psk_b64url", &"<redacted>")
            .field("seed", &"<redacted>")
            .field("paired_before", &self.paired_before)
            .field("heartbeat_interval_ms", &self.heartbeat_interval_ms)
            .field("alarm_after_ms", &self.alarm_after_ms)
            .field("noise_threshold", &self.noise_threshold)
            .field("noise_hold_ms", &self.noise_hold_ms)
            .field("require_dtls_fingerprint", &self.require_dtls_fingerprint)
            .field(
                "pinned_parent",
                &self.pinned_parent.as_ref().map(|_| "<redacted>"),
            )
            .field("pin_window_until_s", &self.pin_window_until_s)
            .field("device_name", &self.device_name)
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
            heartbeat_interval_ms: 10_000,
            alarm_after_ms: 60_000,
            noise_threshold: 0.12,
            noise_hold_ms: 800,
            require_dtls_fingerprint: true,
            pinned_parent: None,
            pin_window_until_s: None,
            device_name: String::new(),
            mailboxes: Vec::new(),
            allow_dev_loopback: false,
            only_local: false,
            project_host: None,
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
