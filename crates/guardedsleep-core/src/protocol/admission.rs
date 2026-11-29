//! The relay admission challenge (ADR-021 section 1).

use serde_json::json;

use super::fields::object;

/// Relay admission nonce: 128 random bits as 22 base64url characters.
pub fn valid_nonce(nonce: &str) -> bool {
    nonce.len() == 22
        && nonce
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// First message of a relay that requires admission: a fresh single-use nonce for this connection.
pub fn encode_challenge(nonce: &str) -> String {
    json!({ "type": "challenge", "nonce": nonce }).to_string()
}

/// The nonce of a `challenge`, `None` for anything else or a malformed nonce.
pub fn parse_challenge(raw: &str) -> Option<String> {
    let o = object(raw)?;
    if o.get("type")?.as_str()? != "challenge" {
        return None;
    }
    let nonce = o.get("nonce")?.as_str()?;
    valid_nonce(nonce).then(|| nonce.to_owned())
}
