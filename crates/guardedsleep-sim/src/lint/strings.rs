//! The checks on one string value of a trace.

use super::Lint;
use super::literals::{has_ipv4, has_ipv6, has_iso_date, strip_synthetic_urls};

const BANNED: &[&str] = &[
    "a=candidate",
    "ice-ufrag",
    "ice-pwd",
    "credential",
    "username",
    "://",
    ".local",
];

/// A token of letters, digits, `_` and `-`: where a key or number could hide in a string.
fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

impl Lint<'_> {
    pub(super) fn string(&mut self, s: &str) {
        let s = &strip_synthetic_urls(s);
        for b in BANNED.iter().filter(|b| s.contains(**b)) {
            self.error(format!("contains `{b}`"));
        }
        let enveloped = self.mask_envelopes(s);
        let masked = self.mask_fingerprints(&enveloped);
        if has_ipv4(&masked) {
            self.error("contains an IPv4 literal");
        }
        if has_ipv6(&masked) {
            self.error("contains an IPv6 literal");
        }
        if has_iso_date(&masked) {
            self.error("contains an absolute date");
        }
        for token in masked.split(|c: char| !is_token_char(c)) {
            self.token(token);
        }
    }

    /// A token that looks like a key, a long hex string or an absolute timestamp.
    fn token(&mut self, token: &str) {
        let hex = token
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        let key_like = token.len() >= 40 && !hex;
        if key_like && token != self.psk {
            self.error(format!(
                "contains a long base64url string that is not the declared PSK (starts `{}`, {} characters)",
                token.chars().take(6).collect::<String>(),
                token.len()
            ));
        }
        if hex && token.len() > 64 {
            self.error("contains an unexpectedly long hex string");
        }
        if token.len() >= 12 && token.bytes().all(|b| b.is_ascii_digit()) {
            self.error("contains a long number (absolute timestamp?)");
        }
    }
}
