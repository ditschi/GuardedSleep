//! The pair proofs: v3 is direction-bound, v2 is the legacy symmetric one.

use proptest::prelude::*;

use crate::pairing::{PairProofBinding, macs_equal, pair_proof_mac_v2_legacy, pair_proof_mac_v3};
use crate::protocol::Role;

// Short values are fine here: the v2 legacy extractor does not validate the length.
const SDP_A: &str = "v=0\r\na=fingerprint:sha-256 AB:CD:EF:01\r\n";
const SDP_B: &str = "v=0\r\na=fingerprint:sha-256 12:34:56:78\r\n";

/// What a v3 proof binds; the fingerprints are free text here.
fn binding<'a>(
    role: Role,
    room_id: &'a str,
    fp_sender: &'a str,
    fp_receiver: &'a str,
) -> PairProofBinding<'a> {
    PairProofBinding {
        sender_role: role,
        room_id,
        fp_sender,
        fp_receiver,
    }
}

/// The v3 proof under `psk` for the binding.
fn proof(psk: &[u8], binding: &PairProofBinding<'_>) -> String {
    pair_proof_mac_v3(psk, binding).unwrap()
}

#[test]
fn v2_mac_is_symmetric_between_peers() {
    let psk = [7u8; 32];
    let a = pair_proof_mac_v2_legacy(&psk, "room", SDP_A, SDP_B).unwrap();
    let b = pair_proof_mac_v2_legacy(&psk, "room", SDP_B, SDP_A).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.len(), 64);
}

#[test]
fn wrong_psk_changes_v2_mac() {
    let a = pair_proof_mac_v2_legacy(&[1u8; 32], "room", SDP_A, SDP_B).unwrap();
    let b = pair_proof_mac_v2_legacy(&[2u8; 32], "room", SDP_A, SDP_B).unwrap();
    assert!(!macs_equal(&a, &b));
}

#[test]
fn v3_mac_is_direction_bound() {
    let psk = [7u8; 32];
    let baby = proof(&psk, &binding(Role::Baby, "room", "aa", "bb"));
    let parent = proof(&psk, &binding(Role::Parent, "room", "bb", "aa"));
    assert_ne!(baby, parent);
    // Reflection: the parent's expectation of the baby proof is mac(baby, fp_b=aa, fp_p=bb).
    assert!(!macs_equal(&baby, &parent));
    assert_eq!(baby.len(), 64);
    let same_role_swapped = proof(&psk, &binding(Role::Baby, "room", "bb", "aa"));
    assert_ne!(baby, same_role_swapped);
}

#[test]
fn v3_mac_binds_psk_room_and_fingerprints() {
    let mac = |psk: u8, room, fa, fb| proof(&[psk; 32], &binding(Role::Baby, room, fa, fb));
    let base = mac(1, "r", "aa", "bb");
    for other in [
        mac(2, "r", "aa", "bb"),
        mac(1, "s", "aa", "bb"),
        mac(1, "r", "ac", "bb"),
        mac(1, "r", "aa", "bc"),
    ] {
        assert!(!macs_equal(&base, &other));
    }
}

#[test]
fn v3_mac_known_answer() {
    // HMAC-SHA256(key = 32 x 0x07, "gs-pair-proof/3|baby|room|aa|bb") computed with Python.
    assert_eq!(
        proof(&[7u8; 32], &binding(Role::Baby, "room", "aa", "bb")),
        "7dc37decc3d8364d712278ceae6b0d636dda429ce8e239e560d1d8aa4e36ae72"
    );
}

#[test]
fn macs_equal_requires_equal_length_and_content() {
    assert!(macs_equal("abc", "abc"));
    assert!(!macs_equal("abc", "and"));
    assert!(!macs_equal("abc", "abcd"));
}

proptest! {
    #[test]
    fn v2_mac_symmetric_for_any_psk(psk in proptest::collection::vec(any::<u8>(), 1..64), room in "[a-z0-9-]{1,32}") {
        let a = pair_proof_mac_v2_legacy(&psk, &room, SDP_A, SDP_B);
        let b = pair_proof_mac_v2_legacy(&psk, &room, SDP_B, SDP_A);
        prop_assert_eq!(a, b);
    }

    #[test]
    fn v3_mac_never_equal_across_roles(psk in proptest::collection::vec(any::<u8>(), 1..64), room in "[a-z0-9-]{1,32}", fa in "[0-9a-f]{8}", fb in "[0-9a-f]{8}") {
        let baby = proof(&psk, &binding(Role::Baby, &room, &fa, &fb));
        let parent = proof(&psk, &binding(Role::Parent, &room, &fa, &fb));
        prop_assert_ne!(baby, parent);
    }
}
