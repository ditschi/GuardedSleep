//! Cases of the pairing: the room id, the proofs and the pin keys and tags.

use serde_json::Value;

use super::Handler;
use super::case::{Case, to_value};
use super::hex::{from_hex, to_hex};
use crate::envelope::{MessageClass, TagKey, envelope_ad, pin_tag};
use crate::pairing::{
    PinPurpose, baby_proof_mac, derive_room_id, pair_proof_mac_v2_legacy, pair_proof_mac_v3,
    parent_proof_mac, pin_subkey,
};

pub(super) const KINDS: &[(&str, Handler)] = &[
    ("derive_room", derive_room),
    ("pair_mac_v3", pair_mac_v3),
    ("pair_mac", pair_mac_v2),
    ("parent_proof", parent_proof),
    ("baby_proof", baby_proof),
    ("pin_subkey", pin_subkey_case),
    ("pin_tag", pin_tag_case),
];

fn derive_room(case: &Case) -> Result<Value, String> {
    to_value(derive_room_id(&case.psk()?))
}

fn pair_mac_v3(case: &Case) -> Result<Value, String> {
    let psk = case.psk()?;
    to_value(pair_proof_mac_v3(
        &psk,
        case.role("sender_role")?,
        case.str("room")?,
        case.str("fp_sender")?,
        case.str("fp_receiver")?,
    ))
}

fn pair_mac_v2(case: &Case) -> Result<Value, String> {
    to_value(pair_proof_mac_v2_legacy(
        &case.psk()?,
        case.str("room")?,
        case.str("local_sdp")?,
        case.str("remote_sdp")?,
    ))
}

fn parent_proof(case: &Case) -> Result<Value, String> {
    let secret = case.secret()?;
    to_value(parent_proof_mac(
        &secret,
        case.str("fp_parent")?,
        case.str("fp_baby")?,
    ))
}

fn baby_proof(case: &Case) -> Result<Value, String> {
    let secret = case.secret()?;
    to_value(baby_proof_mac(
        &secret,
        case.str("fp_baby")?,
        case.str("fp_parent")?,
    ))
}

fn purpose(case: &Case) -> Result<PinPurpose, String> {
    PinPurpose::from_name(case.str("purpose")?).ok_or("bad purpose".to_owned())
}

fn pin_subkey_case(case: &Case) -> Result<Value, String> {
    let secret = case.secret()?;
    to_value(pin_subkey(&secret, purpose(case)?).map(|k| to_hex(&k)))
}

fn pin_tag_case(case: &Case) -> Result<Value, String> {
    let secret = case.secret()?;
    let key = pin_subkey(&secret, purpose(case)?).ok_or("bad secret")?;
    let nonce: [u8; 24] = from_hex(case.str("nonce")?)
        .and_then(|b| b.try_into().ok())
        .ok_or("bad nonce")?;
    let role = case.role("role")?;
    let class = MessageClass::from_name(case.str("class")?).ok_or("bad class")?;
    let body = from_hex(case.str("body")?).ok_or("bad body")?;
    let tag = pin_tag(&TagKey(key), &nonce, &envelope_ad(role, class), &body);
    to_value(to_hex(&tag))
}
