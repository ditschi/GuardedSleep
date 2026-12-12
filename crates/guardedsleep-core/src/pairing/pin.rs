//! The keys and proofs derived from the parent secret.

use hkdf::Hkdf;
use sha2::Sha256;

use super::PARENT_SECRET_LEN;
use super::fingerprint::Fingerprint;
use super::mac::hmac_sha256_hex;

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
    /// The baby's "places full" tag over the attempt's fingerprints (`gs-places-full/1`).
    PlacesFull,
}

impl PinPurpose {
    /// Every purpose, in declaration order: the complete list of HKDF infos of the parent secret.
    /// A removed-device notice reuses `PlacesFull`, so adding an outcome never adds an info.
    pub const ALL: [PinPurpose; 5] = [
        PinPurpose::ParentTag,
        PinPurpose::BabyTag,
        PinPurpose::ParentProof,
        PinPurpose::BabyProof,
        PinPurpose::PlacesFull,
    ];

    pub fn info(self) -> &'static [u8] {
        match self {
            PinPurpose::ParentTag => b"gs-parent-tag/1",
            PinPurpose::BabyTag => b"gs-baby-tag/1",
            PinPurpose::ParentProof => b"gs-parent-proof/1",
            PinPurpose::BabyProof => b"gs-baby-proof/1",
            PinPurpose::PlacesFull => b"gs-places-full/1",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "parent_tag" => PinPurpose::ParentTag,
            "baby_tag" => PinPurpose::BabyTag,
            "parent_proof" => PinPurpose::ParentProof,
            "baby_proof" => PinPurpose::BabyProof,
            "places_full" => PinPurpose::PlacesFull,
            _ => return None,
        })
    }
}

/// The parent secret as the proofs read it: exactly [`PARENT_SECRET_LEN`] bytes, checked once.
/// `Debug` is not implemented, so the bytes cannot reach a log.
#[derive(Clone, Copy)]
pub(crate) struct PinSecret<'a>(pub(crate) &'a [u8; PARENT_SECRET_LEN]);

impl<'a> PinSecret<'a> {
    /// `None` unless the secret is exactly [`PARENT_SECRET_LEN`] bytes.
    pub(crate) fn new(bytes: &'a [u8]) -> Option<Self> {
        <&[u8; PARENT_SECRET_LEN]>::try_from(bytes).ok().map(Self)
    }

    /// `HKDF-SHA256(secret, salt = none, info = purpose)`, 32 bytes.
    pub(crate) fn subkey(&self, purpose: PinPurpose) -> Option<[u8; 32]> {
        let hk = Hkdf::<Sha256>::new(None, self.0);
        let mut out = [0u8; 32];
        hk.expand(purpose.info(), &mut out).ok()?;
        Some(out)
    }
}

/// `HKDF-SHA256(secret, salt = none, info = purpose)`, 32 bytes. `None` unless the secret is
/// exactly [`PARENT_SECRET_LEN`] bytes.
pub fn pin_subkey(secret: &[u8], purpose: PinPurpose) -> Option<[u8; 32]> {
    PinSecret::new(secret)?.subkey(purpose)
}

/// What the baby tells a proven parent it cannot serve. The tag key and prefix are the
/// `places_full` ones (`PinPurpose::PlacesFull`); the outcome is bound into the MAC input, so a
/// notice of one outcome never verifies as the other (`parent-manager-role` D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacesOutcome {
    /// Both places are taken. The input stays the original one (no outcome byte).
    Full,
    /// The baby keeps a tombstone for this pairing: a manager removed the parent device.
    Removed,
}

impl PlacesOutcome {
    /// The byte appended to the MAC input; `None` keeps the original `places_full` input.
    pub(crate) fn byte(self) -> Option<u8> {
        match self {
            PlacesOutcome::Full => None,
            PlacesOutcome::Removed => Some(1),
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "full" => Some(PlacesOutcome::Full),
            "removed" => Some(PlacesOutcome::Removed),
            _ => None,
        }
    }
}

/// Which side's proof of the parent secret is computed.
#[derive(Clone, Copy)]
enum Prover {
    Parent,
    Baby,
    /// The baby's refusal of a proven parent whose place does not exist.
    PlacesFull,
}

impl Prover {
    /// The proof of this side over `first` and `second`, its own digest first.
    fn mac(
        self,
        secret: &PinSecret<'_>,
        first: &Fingerprint,
        second: &Fingerprint,
    ) -> Option<String> {
        let key = secret.subkey(self.purpose())?;
        hmac_sha256_hex(&key, &[self.prefix(), first.as_bytes(), second.as_bytes()])
    }

    fn purpose(self) -> PinPurpose {
        match self {
            Prover::Parent => PinPurpose::ParentProof,
            Prover::Baby => PinPurpose::BabyProof,
            Prover::PlacesFull => PinPurpose::PlacesFull,
        }
    }

    fn prefix(self) -> &'static [u8] {
        match self {
            Prover::Parent => b"gs-parent-proof/1|",
            Prover::Baby => b"gs-baby-proof/1|",
            Prover::PlacesFull => b"gs-places-full/1|",
        }
    }
}

/// The parent proof: `HMAC-SHA256(HKDF(parent_secret, "gs-parent-proof/1"), "gs-parent-proof/1|" || fp_parent || fp_baby)` as
/// lowercase hex, where both fingerprints are the raw 32-byte SHA-256 digests of the two DTLS
/// certificates as the computing side sees them (`fp_parent` is the parent's certificate, `fp_baby`
/// the baby's).
pub(crate) fn parent_proof_mac(
    secret: &PinSecret<'_>,
    fp_parent: &Fingerprint,
    fp_baby: &Fingerprint,
) -> Option<String> {
    Prover::Parent.mac(secret, fp_parent, fp_baby)
}

/// The baby's answer to a pinned parent: `HMAC-SHA256(parent_secret, "gs-baby-proof/1|" ||
/// fp_baby || fp_parent)` over the same raw digests, as lowercase hex. Without it a man in the
/// middle that relays between two DTLS sessions could keep the parent's attempt looking alive
/// while the baby refuses it; the parent trusts a pinned attempt only after this proof.
pub(crate) fn baby_proof_mac(
    secret: &PinSecret<'_>,
    fp_baby: &Fingerprint,
    fp_parent: &Fingerprint,
) -> Option<String> {
    Prover::Baby.mac(secret, fp_baby, fp_parent)
}

/// The `places_full` tag of an attempt, `HMAC-SHA256(HKDF(parent_secret, "gs-places-full/1"),
/// "gs-places-full/1|" || fp_baby || fp_parent)` as lowercase hex. It binds the notice to this
/// attempt's two certificates, so a recorded notice never verifies on another attempt.
pub(crate) fn places_full_mac(
    secret: &PinSecret<'_>,
    fp_baby: &Fingerprint,
    fp_parent: &Fingerprint,
) -> Option<String> {
    places_outcome_mac(secret, PlacesOutcome::Full, fp_baby, fp_parent)
}

/// The tag of a places outcome: the `places_full` tag, with one outcome byte appended to the input
/// for every outcome but `Full` (so the `Full` tag is exactly [`places_full_mac`]). No new key
/// derivation: the same HKDF info `gs-places-full/1`.
pub(crate) fn places_outcome_mac(
    secret: &PinSecret<'_>,
    outcome: PlacesOutcome,
    fp_baby: &Fingerprint,
    fp_parent: &Fingerprint,
) -> Option<String> {
    let key = secret.subkey(PinPurpose::PlacesFull)?;
    let byte = outcome.byte();
    let tail = byte.as_slice();
    hmac_sha256_hex(
        &key,
        &[
            Prover::PlacesFull.prefix(),
            fp_baby.as_bytes(),
            fp_parent.as_bytes(),
            tail,
        ],
    )
}
