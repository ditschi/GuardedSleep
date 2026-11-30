//! The proofs derived from the parent secret.

use super::common::fp_hex;
use crate::pairing::{baby_proof_mac, parent_proof_mac};

#[test]
fn the_parent_proof_binds_the_secret_and_both_fingerprints_in_order() {
    let secret = [0x11u8; 32];
    let (p, b) = (fp_hex(0), fp_hex(32));
    let mac = parent_proof_mac(&secret, &p, &b).unwrap();
    assert_eq!(mac.len(), 64);
    assert_eq!(
        mac,
        "04f40a4b88f93719615e862be67a8ac0f6f788316876a0b3ad15a33e6a34dec8"
    );
    assert_ne!(Some(mac.clone()), parent_proof_mac(&secret, &b, &p));
    assert_ne!(Some(mac.clone()), parent_proof_mac(&[0x12u8; 32], &p, &b));
}

#[test]
fn a_secret_or_fingerprint_of_the_wrong_shape_has_no_proof() {
    let secret = [0x11u8; 32];
    let (p, b) = (fp_hex(0), fp_hex(32));
    assert_eq!(parent_proof_mac(&secret[..31], &p, &b), None);
    assert_eq!(parent_proof_mac(&secret, &p[1..], &b), None);
    assert_eq!(
        parent_proof_mac(&secret, &p, "zz".repeat(32).as_str()),
        None
    );
}

#[test]
fn the_baby_proof_differs_from_the_parent_proof_over_the_same_digests() {
    let secret = [0x11u8; 32];
    let (p, b) = (fp_hex(0), fp_hex(32));
    assert_ne!(
        parent_proof_mac(&secret, &p, &b),
        baby_proof_mac(&secret, &p, &b)
    );
}
