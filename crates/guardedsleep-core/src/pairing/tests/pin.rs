//! The proofs derived from the parent secret.

use super::common::fp_hex;
use crate::pairing::{Fingerprint, PinSecret, baby_proof_mac, parent_proof_mac};

fn fingerprint(seed: u8) -> Fingerprint {
    Fingerprint::from_hex(&fp_hex(seed)).unwrap()
}

#[test]
fn the_parent_proof_binds_the_secret_and_both_fingerprints_in_order() {
    let (secret, other) = ([0x11u8; 32], [0x12u8; 32]);
    let (p, b) = (fingerprint(0), fingerprint(32));
    let mac = parent_proof_mac(&PinSecret(&secret), &p, &b).unwrap();
    assert_eq!(mac.len(), 64);
    assert_eq!(
        mac,
        "04f40a4b88f93719615e862be67a8ac0f6f788316876a0b3ad15a33e6a34dec8"
    );
    assert_ne!(
        Some(mac.clone()),
        parent_proof_mac(&PinSecret(&secret), &b, &p)
    );
    assert_ne!(
        Some(mac.clone()),
        parent_proof_mac(&PinSecret(&other), &p, &b)
    );
}

#[test]
fn a_secret_or_fingerprint_of_the_wrong_shape_does_not_parse() {
    let secret = [0x11u8; 32];
    assert!(PinSecret::new(&secret).is_some());
    assert!(PinSecret::new(&secret[..31]).is_none());
    let p = fp_hex(0);
    assert!(Fingerprint::from_hex(&p).is_some());
    assert!(Fingerprint::from_hex(&p[1..]).is_none());
    assert!(Fingerprint::from_hex(&"zz".repeat(32)).is_none());
}

#[test]
fn the_baby_proof_differs_from_the_parent_proof_over_the_same_digests() {
    let secret = [0x11u8; 32];
    let (p, b) = (fingerprint(0), fingerprint(32));
    assert_ne!(
        parent_proof_mac(&PinSecret(&secret), &p, &b),
        baby_proof_mac(&PinSecret(&secret), &p, &b)
    );
}
