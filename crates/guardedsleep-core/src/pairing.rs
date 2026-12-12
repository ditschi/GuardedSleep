//! QR pairing material, the PSK-derived room id and the direction-bound `pair_proof` MAC that
//! binds the PSK to both DTLS certificates (ADR-004 amendment, ADR-017 §1).
//!
//! One module per piece: `fingerprint` for what an SDP commits to, `psk` for the key and its room
//! id, the proof over the DataChannel ([`pair_proof_mac_v3`]), the relay admission
//! ([`admission_mac`]), and `parent_secret` and `pin` for the keys and proofs derived from the
//! parent secret.

// Untrusted input is parsed here: return errors instead of panicking (AGENTS.md §5.3).
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use crate::protocol::Role;

mod admission_key;
mod fingerprint;
mod hex;
mod legacy;
mod mac;
mod parent_secret;
mod pin;
mod psk;

#[cfg(test)]
mod tests;

pub use admission_key::{AdmissionKey, derive_admission_key, derive_admission_key_from_b64url};
pub(crate) use fingerprint::Fingerprint;
pub use fingerprint::{
    extract_sha256_fingerprint, extract_sha256_fingerprint_v2_legacy, normalize_dtls_fingerprint,
};
pub use legacy::pair_proof_mac_v2_legacy;
pub use mac::macs_equal;
pub use parent_secret::{PARENT_SECRET_LEN, ParentSecret};
pub use pin::{PinPurpose, PlacesOutcome, pin_subkey};
pub(crate) use pin::{
    PinSecret, baby_proof_mac, parent_proof_mac, places_full_mac, places_outcome_mac,
};
pub use psk::{decode_psk, derive_room_id, encode_psk};

use mac::hmac_sha256_hex;

const PROOF_PREFIX: &str = "gs-pair-proof/3|";

/// What a v3 pair proof binds besides the PSK: who sends it, in which room, and the two
/// certificate fingerprints in sending order. `fp_*` are normalized fingerprints (see
/// [`extract_sha256_fingerprint`]).
#[derive(Clone, Copy, Debug)]
pub struct PairProofBinding<'a> {
    pub sender_role: Role,
    pub room_id: &'a str,
    pub fp_sender: &'a str,
    pub fp_receiver: &'a str,
}

/// Direction-bound proof (v3): HMAC-SHA256(psk, "gs-pair-proof/3|role|room|fp_sender|fp_receiver")
/// as lowercase hex. Each side sends its own proof and verifies the peer's with roles and
/// fingerprints swapped, so a reflected proof never verifies.
pub fn pair_proof_mac_v3(psk: &[u8], binding: &PairProofBinding<'_>) -> Option<String> {
    let PairProofBinding {
        sender_role,
        room_id,
        fp_sender,
        fp_receiver,
    } = binding;
    let canonical = format!(
        "{PROOF_PREFIX}{}|{room_id}|{fp_sender}|{fp_receiver}",
        sender_role.as_str()
    );
    hmac_sha256_hex(psk, &[canonical.as_bytes()])
}

const ADMISSION_PREFIX: &str = "gs-relay-admit/2|";

/// What a joiner's answer to a relay `challenge` binds: the relay's nonce (fresh per connection)
/// and the joiner's role (direction), so a recorded answer is useless on any other connection or
/// role. There is no room id: on a LAN relay the key itself identifies the pairing, and a room
/// id in clear on `ws://` would be a stable identifier for passive observers.
#[derive(Clone, Copy, Debug)]
pub struct AdmissionChallenge<'a> {
    pub nonce: &'a str,
    pub role: Role,
}

/// Joiner's answer to a relay `challenge`:
/// HMAC-SHA256(key, "gs-relay-admit/2|nonce|role") as lowercase hex.
pub fn admission_mac(key: &AdmissionKey, challenge: &AdmissionChallenge<'_>) -> Option<String> {
    let AdmissionChallenge { nonce, role } = challenge;
    let canonical = format!("{ADMISSION_PREFIX}{nonce}|{}", role.as_str());
    hmac_sha256_hex(&key.0, &[canonical.as_bytes()])
}

pub fn verify_admission(
    key: &AdmissionKey,
    challenge: &AdmissionChallenge<'_>,
    presented_mac: &str,
) -> bool {
    admission_mac(key, challenge).is_some_and(|m| macs_equal(&m, presented_mac))
}
