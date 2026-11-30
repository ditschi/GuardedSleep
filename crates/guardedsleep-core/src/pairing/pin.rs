//! The keys and proofs derived from the parent secret.

use hkdf::Hkdf;
use sha2::Sha256;

use super::PARENT_SECRET_LEN;

/// What a key derived from the parent secret is for. The secret itself is never used as a key:
/// `HKDF-SHA256(parent_secret, info)` gives one key per purpose, so a tag key can never be
/// confused with a proof key (`alpha-connection-model` design section 4, security review).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinPurpose {
    /// Tags on the parent's envelopes (`gs-parent-tag/1`).
    ParentTag,
    /// Tags on the baby's envelopes (`gs-baby-tag/1`).
    BabyTag,
    /// The parent's proof over the DataChannel (`gs-parent-proof/1`).
    ParentProof,
    /// The baby's proof over the DataChannel (`gs-baby-proof/1`).
    BabyProof,
}

impl PinPurpose {
    pub fn info(self) -> &'static [u8] {
        match self {
            PinPurpose::ParentTag => b"gs-parent-tag/1",
            PinPurpose::BabyTag => b"gs-baby-tag/1",
            PinPurpose::ParentProof => b"gs-parent-proof/1",
            PinPurpose::BabyProof => b"gs-baby-proof/1",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "parent_tag" => PinPurpose::ParentTag,
            "baby_tag" => PinPurpose::BabyTag,
            "parent_proof" => PinPurpose::ParentProof,
            "baby_proof" => PinPurpose::BabyProof,
            _ => return None,
        })
    }
}

/// `HKDF-SHA256(secret, salt = none, info = purpose)`, 32 bytes. `None` unless the secret is
/// exactly [`PARENT_SECRET_LEN`] bytes.
pub fn pin_subkey(secret: &[u8], purpose: PinPurpose) -> Option<[u8; 32]> {
    if secret.len() != PARENT_SECRET_LEN {
        return None;
    }
    let hk = Hkdf::<Sha256>::new(None, secret);
    let mut out = [0u8; 32];
    hk.expand(purpose.info(), &mut out).ok()?;
    Some(out)
}
