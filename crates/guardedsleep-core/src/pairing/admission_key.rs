//! The key a relay admits joiners with (ADR-021 section 1).

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ctutils::CtEq;
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

const ADMISSION_INFO: &[u8] = b"guardedsleep relay admission v1";

/// Key a relay uses to admit joiners (ADR-021 section 1): HKDF-SHA256(psk, empty salt,
/// info `guardedsleep relay admission v1`), 32 bytes. It cannot be turned back into the PSK, so a
/// relay that holds it never learns the pairing secret. `Debug` never prints the key, equality
/// takes the same time for every pair of keys, and there is no `Clone`: a copy of a secret that
/// is wiped on drop must be made on purpose, from the base64url form or the PSK.
pub struct AdmissionKey(pub(super) [u8; 32]);

impl PartialEq for AdmissionKey {
    fn eq(&self, other: &Self) -> bool {
        self.0.ct_eq(&other.0).to_bool()
    }
}

impl Eq for AdmissionKey {}

impl std::fmt::Debug for AdmissionKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AdmissionKey(..)")
    }
}

// A relay holds these in memory only; wiping on drop makes "zeroized on DELETE" true for every
// holder (local PC mode, AGENTS.md section 7.2).
impl Drop for AdmissionKey {
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(&mut self.0);
    }
}

impl AdmissionKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// base64url without padding (43 characters), the form handed to a relay over loopback.
    pub fn to_b64url(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0)
    }

    pub fn from_b64url(s: &str) -> Option<Self> {
        // The decoded copy is wiped when it goes out of scope.
        let bytes = Zeroizing::new(URL_SAFE_NO_PAD.decode(s.trim()).ok()?);
        Some(Self(bytes.as_slice().try_into().ok()?))
    }
}

pub fn derive_admission_key(psk: &[u8]) -> AdmissionKey {
    let hk = Hkdf::<Sha256>::new(None, psk);
    let mut okm = [0u8; 32];
    // Infallible: HKDF-SHA256 only rejects outputs longer than 255 * 32 bytes.
    #[allow(clippy::expect_used)]
    hk.expand(ADMISSION_INFO, &mut okm)
        .expect("32 bytes is a valid HKDF-SHA256 output length");
    AdmissionKey(okm)
}

/// The admission key of a PSK given in base64url (the form the web client holds), or `None` when
/// it is not base64url. The decoded PSK is wiped when it goes out of scope.
pub fn derive_admission_key_from_b64url(psk_b64url: &str) -> Option<AdmissionKey> {
    let psk = Zeroizing::new(super::decode_psk(psk_b64url)?);
    Some(derive_admission_key(&psk))
}
