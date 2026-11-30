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

pub use admission_key::{AdmissionKey, derive_admission_key};
pub(crate) use fingerprint::Fingerprint;
pub use fingerprint::{
    extract_sha256_fingerprint, extract_sha256_fingerprint_v2_legacy, normalize_dtls_fingerprint,
};
pub use legacy::pair_proof_mac_v2_legacy;
pub use mac::macs_equal;
pub use parent_secret::{PARENT_SECRET_LEN, ParentSecret};
pub use pin::{PinPurpose, pin_subkey};
pub(crate) use pin::{PinSecret, baby_proof_mac, parent_proof_mac};
pub use psk::{decode_psk, derive_room_id, encode_psk};

use mac::hmac_sha256_hex;

// The two functions below keep the positional argument lists of the public API, which the
// simulator and the relay call; a parameter object would change that API.

const PROOF_PREFIX: &str = "gs-pair-proof/3|";

/// Direction-bound proof (v3): HMAC-SHA256(psk, "gs-pair-proof/3|role|room|fp_sender|fp_receiver")
/// as lowercase hex. `fp_*` are normalized fingerprints (see
/// [`extract_sha256_fingerprint`]). Each side sends its own
/// proof and verifies the peer's with roles and fingerprints swapped, so a reflected proof never
/// verifies.
pub fn pair_proof_mac_v3(
    psk: &[u8],
    sender_role: Role,
    room_id: &str,
    fp_sender: &str,
    fp_receiver: &str,
) -> Option<String> {
    let canonical = format!(
        "{PROOF_PREFIX}{}|{room_id}|{fp_sender}|{fp_receiver}",
        sender_role.as_str()
    );
    hmac_sha256_hex(psk, &[canonical.as_bytes()])
}

const ADMISSION_PREFIX: &str = "gs-relay-admit/1|";

/// Joiner's answer to a relay `challenge`:
/// HMAC-SHA256(key, "gs-relay-admit/1|nonce|role|room") as lowercase hex. The nonce is fresh per
/// connection and the role (direction) and room are bound in, so a recorded answer is useless on
/// any other connection, role or room.
pub fn admission_mac(key: &AdmissionKey, nonce: &str, role: Role, room_id: &str) -> Option<String> {
    let canonical = format!("{ADMISSION_PREFIX}{nonce}|{}|{room_id}", role.as_str());
    hmac_sha256_hex(&key.0, &[canonical.as_bytes()])
}

pub fn verify_admission(
    key: &AdmissionKey,
    nonce: &str,
    role: Role,
    room_id: &str,
    presented_mac: &str,
) -> bool {
    admission_mac(key, nonce, role, room_id).is_some_and(|m| macs_equal(&m, presented_mac))
}
