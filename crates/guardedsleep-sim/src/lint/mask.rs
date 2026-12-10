//! Replacing the parts of a string that are allowed to look like secrets (synthetic sealed
//! envelopes, synthetic DTLS fingerprints) after checking they really are synthetic.

use guardedsleep_core::pairing::decode_psk;
use guardedsleep_core::testing::{decode_message, seal_key};
use serde_json::json;

use super::Lint;
use crate::world::{SYNTH_FP_PREFIX_HEX, SYNTH_PSK_NAMES, synthetic_psk};

impl Lint<'_> {
    /// Replaces every sealed envelope (`"env":"<base64url>"` of a relay `signal`) by `ENV` after
    /// checking that it decrypts under a synthetic PSK (the declared one, or any of the named
    /// ones a scenario uses for its other pairings). Ciphertext of a synthetic key says nothing about a
    /// real pairing; ciphertext that opens under none of them might.
    pub(super) fn mask_envelopes(&mut self, text: &str) -> String {
        const KEY: &str = "\"env\":\"";
        let keys: Vec<Vec<u8>> = std::iter::once(decode_psk(self.psk).unwrap_or_default())
            .chain(SYNTH_PSK_NAMES.iter().map(|n| synthetic_psk(n)))
            .collect();
        let mut out = String::new();
        let mut rest = text;
        while let Some(i) = rest.find(KEY) {
            let after = &rest[i + KEY.len()..];
            let end = after
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
                .unwrap_or(after.len());
            let envelope = json!({ "env": &after[..end] });
            if !keys.iter().any(|k| {
                seal_key(k)
                    .and_then(|key| decode_message(&key, &envelope))
                    .is_some()
            }) {
                self.error("contains a sealed envelope that does not open under a synthetic PSK");
            }
            out.push_str(&rest[..i + KEY.len()]);
            out.push_str("ENV");
            rest = &after[end..];
        }
        out.push_str(rest);
        out
    }

    /// Replaces every `a=fingerprint:sha-256 <value>` by `FP` after checking the value is
    /// synthetic.
    pub(super) fn mask_fingerprints(&mut self, text: &str) -> String {
        const KEY: &str = "a=fingerprint:sha-256 ";
        let mut out = String::new();
        let mut rest = text;
        while let Some(i) = rest.find(KEY) {
            out.push_str(&rest[..i]);
            let after = &rest[i + KEY.len()..];
            let end = after
                .find(|c: char| !(c.is_ascii_hexdigit() || c == ':'))
                .unwrap_or(after.len());
            let value: String = after[..end].replace(':', "").to_ascii_lowercase();
            if !value.starts_with(SYNTH_FP_PREFIX_HEX) {
                self.error("non-synthetic DTLS fingerprint");
            }
            out.push_str("FP");
            rest = &after[end..];
        }
        out.push_str(rest);
        out
    }
}
