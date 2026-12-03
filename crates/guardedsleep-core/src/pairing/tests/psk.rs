//! The pairing key and the room id.

use crate::pairing::{decode_psk, derive_room_id, encode_psk};

// spec: pairing/room-id-from-a-known-psk
#[test]
fn room_id_matches_independent_hkdf_computation() {
    // Expected value computed with Python hmac/hashlib (HKDF extract with a zero salt, one
    // expand block), independent of the hkdf crate.
    let psk: Vec<u8> = (0u8..32).collect();
    assert_eq!(derive_room_id(&psk), "FrcBBWi_uGBOkaphqPhl_w");
    assert_eq!(derive_room_id(&psk).len(), 22);
}

#[test]
fn room_id_depends_on_psk_only() {
    assert_ne!(derive_room_id(&[1u8; 32]), derive_room_id(&[2u8; 32]));
    assert_eq!(derive_room_id(&[1u8; 32]), derive_room_id(&[1u8; 32]));
}

#[test]
fn psk_round_trips_with_and_without_padding() {
    let raw = [0xfbu8, 0xff, 0x01];
    let enc = encode_psk(&raw);
    assert_eq!(decode_psk(&enc).unwrap(), raw);
    assert_eq!(decode_psk(&format!("{enc}=")).unwrap(), raw);
    assert!(decode_psk("***").is_none());
}
