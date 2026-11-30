//! HMAC-SHA256 as lowercase hex, the one primitive every proof of this module is built on.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use super::hex::hex;

/// `HMAC-SHA256(key, parts concatenated)` as lowercase hex; `None` for a key HMAC cannot use.
pub(super) fn hmac_sha256_hex(key: &[u8], parts: &[&[u8]]) -> Option<String> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).ok()?;
    for part in parts {
        mac.update(part);
    }
    Some(hex(&mac.finalize().into_bytes()))
}

/// Constant-time comparison so a remote peer cannot probe the expected MAC byte by byte.
pub fn macs_equal(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes()
        .zip(b.bytes())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}
