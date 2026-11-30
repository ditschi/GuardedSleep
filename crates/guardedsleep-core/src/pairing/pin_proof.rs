//! The proofs of the parent secret over the two DTLS certificates.

use super::hex::fingerprint_bytes;
use super::mac::hmac_sha256_hex;
use super::pin::{PinPurpose, pin_subkey};

/// Which side's proof of the parent secret is computed.
#[derive(Clone, Copy)]
enum Prover {
    Parent,
    Baby,
}

impl Prover {
    /// The proof of this side over `first` and `second`, its own digest first.
    fn mac(self, secret: &[u8], first: &str, second: &str) -> Option<String> {
        let key = pin_subkey(secret, self.purpose())?;
        let first = fingerprint_bytes(first)?;
        let second = fingerprint_bytes(second)?;
        hmac_sha256_hex(&key, &[self.prefix(), &first, &second])
    }

    fn purpose(self) -> PinPurpose {
        match self {
            Prover::Parent => PinPurpose::ParentProof,
            Prover::Baby => PinPurpose::BabyProof,
        }
    }

    fn prefix(self) -> &'static [u8] {
        match self {
            Prover::Parent => b"gs-parent-proof/1|",
            Prover::Baby => b"gs-baby-proof/1|",
        }
    }
}

/// The parent proof: `HMAC-SHA256(HKDF(parent_secret, "gs-parent-proof/1"), "gs-parent-proof/1|" || fp_parent || fp_baby)` as
/// lowercase hex, where both fingerprints are the raw 32-byte SHA-256 digests of the two DTLS
/// certificates as the computing side sees them (`fp_parent` is the parent's certificate, `fp_baby`
/// the baby's). `None` for a secret of the wrong length or a fingerprint that is not 64 hex
/// characters (normalized as in
/// [`extract_sha256_fingerprint`](super::extract_sha256_fingerprint)).
pub fn parent_proof_mac(secret: &[u8], fp_parent: &str, fp_baby: &str) -> Option<String> {
    Prover::Parent.mac(secret, fp_parent, fp_baby)
}

/// The baby's answer to a pinned parent: `HMAC-SHA256(parent_secret, "gs-baby-proof/1|" ||
/// fp_baby || fp_parent)` over the same raw digests, as lowercase hex. Without it a man in the
/// middle that relays between two DTLS sessions could keep the parent's attempt looking alive
/// while the baby refuses it; the parent trusts a pinned attempt only after this proof.
pub fn baby_proof_mac(secret: &[u8], fp_baby: &str, fp_parent: &str) -> Option<String> {
    Prover::Baby.mac(secret, fp_baby, fp_parent)
}
