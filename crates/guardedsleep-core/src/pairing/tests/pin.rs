//! The proofs derived from the parent secret.

use super::common::fp_hex;
use crate::pairing::{
    Fingerprint, PinPurpose, PinSecret, PlacesOutcome, baby_proof_mac, parent_proof_mac,
    places_outcome_mac,
};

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

const OUTCOME_SECRET: [u8; 32] = [0x11; 32];
const OUTCOME_BABY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";
const OUTCOME_PARENT: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";

fn outcome(outcome: PlacesOutcome, secret: &[u8; 32], baby: &str, parent: &str) -> Option<String> {
    let (baby, parent) = (Fingerprint::from_hex(baby)?, Fingerprint::from_hex(parent)?);
    places_outcome_mac(&PinSecret(secret), outcome, &baby, &parent)
}

// spec: link-supervision/tombstone-answers-once
#[test]
fn the_removed_tag_is_the_places_full_tag_with_one_outcome_byte() {
    // Computed independently: HMAC(HKDF(secret, "gs-places-full/1"), "gs-places-full/1|" ||
    // fp_baby || fp_parent || 0x01); the full outcome keeps the unchanged input.
    let full = outcome(
        PlacesOutcome::Full,
        &OUTCOME_SECRET,
        OUTCOME_BABY,
        OUTCOME_PARENT,
    );
    assert_eq!(
        full.as_deref(),
        Some("1396df8becec2c09dcca890242173eb20bfe4562a0a21d6ab304f16929845c18")
    );
    let removed = outcome(
        PlacesOutcome::Removed,
        &OUTCOME_SECRET,
        OUTCOME_BABY,
        OUTCOME_PARENT,
    );
    assert_eq!(
        removed.as_deref(),
        Some("4be52d4f409d0e206043e5e41a61216da5f406dfba29d52f3bac443f329076b2")
    );
}

// spec: link-supervision/tombstone-answers-once
// spec: pairing/a-tag-of-one-outcome-never-verifies-as-the-other
#[test]
fn the_removed_tag_binds_key_attempt_and_outcome() {
    let removed = outcome(
        PlacesOutcome::Removed,
        &OUTCOME_SECRET,
        OUTCOME_BABY,
        OUTCOME_PARENT,
    );
    let other_key = outcome(
        PlacesOutcome::Removed,
        &[0x12; 32],
        OUTCOME_BABY,
        OUTCOME_PARENT,
    );
    let other_room = outcome(
        PlacesOutcome::Removed,
        &OUTCOME_SECRET,
        OUTCOME_PARENT,
        OUTCOME_BABY,
    );
    let full = outcome(
        PlacesOutcome::Full,
        &OUTCOME_SECRET,
        OUTCOME_BABY,
        OUTCOME_PARENT,
    );
    assert!(removed.is_some());
    assert_ne!(removed, other_key, "another secret");
    assert_ne!(
        removed, other_room,
        "another attempt (swapped fingerprints)"
    );
    assert_ne!(removed, full, "the outcome byte is part of the input");
}

// spec: link-supervision/tombstone-answers-once
#[test]
fn a_removed_notice_adds_no_key_derivation_label() {
    // The tombstone reuses the existing key: exactly the five known HKDF infos exist.
    let infos: Vec<&[u8]> = PinPurpose::ALL.iter().map(|p| p.info()).collect();
    assert_eq!(
        infos,
        vec![
            &b"gs-parent-tag/1"[..],
            b"gs-baby-tag/1",
            b"gs-parent-proof/1",
            b"gs-baby-proof/1",
            b"gs-places-full/1",
        ]
    );
    assert_eq!(PinPurpose::from_name("places_removed"), None);
}

// spec: link-supervision/tombstone-answers-once
#[test]
fn the_outcome_byte_table_is_fixed_and_every_outcome_tags_differently() {
    // Full keeps the unchanged 81-byte input (prefix 17 + two 32-byte digests), Removed appends 0x01.
    let table = [
        (PlacesOutcome::Full, None),
        (PlacesOutcome::Removed, Some(1u8)),
    ];
    for (outcome_kind, byte) in table {
        assert_eq!(outcome_kind.byte(), byte);
    }
    let tags: Vec<_> = table
        .iter()
        .map(|(o, _)| outcome(*o, &OUTCOME_SECRET, OUTCOME_BABY, OUTCOME_PARENT))
        .collect();
    assert!(tags.iter().all(Option::is_some));
    assert_ne!(tags[0], tags[1]);
}
