//! The relay admission key and MAC.

use crate::pairing::{
    AdmissionChallenge, AdmissionKey, admission_mac, derive_admission_key, encode_psk,
    verify_admission,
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
        Some(key.clone())
    );
    assert_eq!(AdmissionKey::from_b64url("short"), None);
    assert_eq!(format!("{key:?}"), "AdmissionKey(..)");
}

fn challenge<'a>(nonce: &'a str, role: Role, room_id: &'a str) -> AdmissionChallenge<'a> {
    AdmissionChallenge {
        nonce,
        role,
        room_id,
    }
}

#[test]
fn admission_mac_binds_nonce_role_and_room() {
    let key = derive_admission_key(&[1u8; 32]);
    let n1 = "AAAAAAAAAAAAAAAAAAAAAA";
    let n2 = "BBBBBBBBBBBBBBBBBBBBBB";
    let mac = admission_mac(&key, &challenge(n1, Role::Parent, "room")).unwrap();
    assert_eq!(mac.len(), 64);
    assert!(verify_admission(
        &key,
        &challenge(n1, Role::Parent, "room"),
        &mac
    ));
    assert!(
        !verify_admission(&key, &challenge(n2, Role::Parent, "room"), &mac),
        "replayed nonce"
    );
    assert!(
        !verify_admission(&key, &challenge(n1, Role::Baby, "room"), &mac),
        "other direction"
    );
    assert!(
        !verify_admission(&key, &challenge(n1, Role::Parent, "other"), &mac),
        "other room"
    );
    let other = derive_admission_key(&[2u8; 32]);
    assert!(
        !verify_admission(&other, &challenge(n1, Role::Parent, "room"), &mac),
        "other key"
    );
}
