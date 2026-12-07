//! The relay admission key and MAC.

use crate::pairing::{
    AdmissionChallenge, AdmissionKey, admission_mac, derive_admission_key,
    derive_admission_key_from_b64url, encode_psk, verify_admission,
};
use crate::protocol::Role;

#[test]
fn admission_key_is_stable_and_not_the_psk() {
    let psk = [7u8; 32];
    let key = derive_admission_key(&psk);
    assert_eq!(key, derive_admission_key(&psk));
    assert_ne!(key.to_b64url(), encode_psk(&psk));
    assert_ne!(key, derive_admission_key(&[8u8; 32]));
    assert_eq!(
        AdmissionKey::from_b64url(&key.to_b64url()),
        Some(derive_admission_key(&psk))
    );
    assert_eq!(AdmissionKey::from_b64url("short"), None);
    assert_eq!(format!("{key:?}"), "AdmissionKey(..)");
}

#[test]
fn keys_that_differ_in_any_single_byte_are_unequal() {
    let base = [3u8; 32];
    for i in 0..32 {
        let mut other = base;
        other[i] ^= 1;
        assert_ne!(
            AdmissionKey::from_bytes(base),
            AdmissionKey::from_bytes(other)
        );
    }
    assert_eq!(
        AdmissionKey::from_bytes(base),
        AdmissionKey::from_bytes(base)
    );
}

fn challenge(nonce: &str, role: Role) -> AdmissionChallenge<'_> {
    AdmissionChallenge { nonce, role }
}

#[test]
fn admission_mac_binds_nonce_and_role() {
    let key = derive_admission_key(&[1u8; 32]);
    let n1 = "AAAAAAAAAAAAAAAAAAAAAA";
    let n2 = "BBBBBBBBBBBBBBBBBBBBBB";
    let mac = admission_mac(&key, &challenge(n1, Role::Parent)).unwrap();
    assert_eq!(mac.len(), 64);
    assert!(verify_admission(&key, &challenge(n1, Role::Parent), &mac));
    assert!(
        !verify_admission(&key, &challenge(n2, Role::Parent), &mac),
        "replayed nonce"
    );
    assert!(
        !verify_admission(&key, &challenge(n1, Role::Baby), &mac),
        "other direction"
    );
    let other = derive_admission_key(&[2u8; 32]);
    assert!(
        !verify_admission(&other, &challenge(n1, Role::Parent), &mac),
        "other key"
    );
}

/// The vector `admission: parent mac` (conformance.json) pins the exact input
/// `gs-relay-admit/2|nonce|role` against an independent HMAC; this pins that the MAC of a key
/// is the same for every caller, i.e. nothing but nonce and role goes in.
#[test]
fn admission_mac_depends_on_nothing_but_key_nonce_and_role() {
    let key = derive_admission_key(&[1u8; 32]);
    let nonce = "AAAAAAAAAAAAAAAAAAAAAA";
    let a = admission_mac(&key, &challenge(nonce, Role::Parent)).unwrap();
    let b = admission_mac(&key, &challenge(nonce, Role::Parent)).unwrap();
    assert_eq!(a, b);
    assert_ne!(
        a,
        admission_mac(&key, &challenge(nonce, Role::Baby)).unwrap()
    );
}

#[test]
fn admission_key_from_a_base64url_psk_matches_the_bytes_derivation() {
    let psk = [7u8; 32];
    assert_eq!(
        derive_admission_key_from_b64url(&encode_psk(&psk)),
        Some(derive_admission_key(&psk))
    );
    assert_eq!(derive_admission_key_from_b64url("not base64url!"), None);
}
