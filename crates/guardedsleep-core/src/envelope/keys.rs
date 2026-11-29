//! Key derivation and the pin tag key.

use chacha20poly1305::{Key, KeyInit, XChaCha20Poly1305};
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroize;

/// What a key derived from the PSK is for. One HKDF info string per purpose; the room id and the
/// relay-admission key keep their own derivations in `pairing`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// The envelope seal key.
    Seal,
}

impl Purpose {
    fn info(self) -> &'static [u8] {
        match self {
            Purpose::Seal => b"guardedsleep seal v1",
        }
    }

    /// Name used by the conformance vectors.
    #[cfg(any(test, feature = "conformance"))]
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "seal" => Purpose::Seal,
            _ => return None,
        })
    }
}

/// 32 secret bytes; wiped on drop and never printed.
pub struct SecretKey([u8; 32]);

impl SecretKey {
    /// Exposes the raw key: conformance vectors and the log canary (`testing`) only, never in a
    /// release build.
    #[cfg(any(test, feature = "conformance", feature = "testing"))]
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl Drop for SecretKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl std::fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretKey(<redacted>)")
    }
}

/// HKDF-SHA256: one extract over the PSK with an empty salt, then an expand with the purpose's
/// info string. Returns `None` for an empty PSK.
pub fn derive_key(psk: &[u8], purpose: Purpose) -> Option<SecretKey> {
    if psk.is_empty() {
        return None;
    }
    // `None` is the empty salt (RFC 5869: it stands for HashLen zero bytes, which HMAC treats
    // exactly like an empty key).
    let (mut prk, hk) = Hkdf::<Sha256>::extract(None, psk);
    prk.as_mut_slice().zeroize();
    let mut out = [0u8; 32];
    hk.expand(purpose.info(), &mut out).ok()?;
    let key = SecretKey(out);
    out.zeroize();
    Some(key)
}

pub(super) fn cipher(key: &SecretKey) -> XChaCha20Poly1305 {
    // The cipher keeps its own copy (wiped on drop); wipe the temporary one.
    let mut k = Key::from(key.0);
    let c = XChaCha20Poly1305::new(&k);
    k.as_mut_slice().zeroize();
    c
}
