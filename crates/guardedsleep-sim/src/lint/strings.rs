//! The checks on one string value of a trace.

use super::Lint;
use super::literals::TraceString;

const BANNED: &[&str] = &[
    "a=candidate",
    "ice-ufrag",
    "ice-pwd",
    "credential",
    "username",
    "://",
    ".local",
];

/// A run of letters, digits, `_` and `-`: where a key or number could hide in a string.
struct Token<'a>(&'a str);

impl Token<'_> {
    fn is_hex(&self) -> bool {
        self.0
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    }

    fn is_number(&self) -> bool {
        self.0.bytes().all(|b| b.is_ascii_digit())
    }
}

impl TraceString<'_> {
    fn tokens(&self) -> impl Iterator<Item = Token<'_>> {
        self.0
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .map(Token)
    }
}

impl Lint<'_> {
    pub(super) fn string(&mut self, value: &TraceString) {
        let stripped = value.without_synthetic_urls();
        let s = &stripped;
        for b in BANNED.iter().filter(|b| s.contains(**b)) {
            self.error(format!("contains `{b}`"));
        }
        let enveloped = self.mask_envelopes(&TraceString(s));
        let masked = self.mask_fingerprints(&TraceString(&enveloped));
        let masked = TraceString(&masked);
        if masked.has_ipv4() {
            self.error("contains an IPv4 literal");
        }
        if masked.has_ipv6() {
            self.error("contains an IPv6 literal");
        }
        if masked.has_iso_date() {
            self.error("contains an absolute date");
        }
        for token in masked.tokens() {
            self.token(&token);
        }
    }

    /// A token that looks like a key, a long hex string or an absolute timestamp.
    fn token(&mut self, token: &Token) {
        let (text, hex) = (token.0, token.is_hex());
        let key_like = text.len() >= 40 && !hex;
        if key_like && text != self.psk {
            self.error(format!(
                "contains a long base64url string that is not the declared PSK (starts `{}`, {} characters)",
                text.chars().take(6).collect::<String>(),
                text.len()
            ));
        }
        if hex && text.len() > 64 {
            self.error("contains an unexpectedly long hex string");
        }
        if text.len() >= 12 && token.is_number() {
            self.error("contains a long number (absolute timestamp?)");
        }
    }
}
