//! Cases of the pairing: the room id, the proofs and the pin keys and tags.

use serde_json::Value;

use super::Handler;
use super::case::{Case, to_value};
use super::hex::{from_hex, to_hex};
use crate::envelope::{MessageClass, TagKey, envelope_ad, pin_tag};
use crate::pairing::{
    Fingerprint, PairProofBinding, PinPurpose, PinSecret, PlacesOutcome, baby_proof_mac,
    derive_room_id, macs_equal, pair_proof_mac_v2_legacy, pair_proof_mac_v3, parent_proof_mac,
    pin_subkey, places_full_mac, places_outcome_mac,
};

pub(super) const KINDS: &[(&str, Handler)] = &[
    ("derive_room", derive_room),
    ("pair_mac_v3", pair_mac_v3),
    ("pair_mac", pair_mac_v2),
    ("parent_proof", parent_proof),
    ("baby_proof", baby_proof),
    ("places_full", places_full),
    ("places_outcome", places_outcome),
    ("places_notice", places_notice),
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
        &PairProofBinding {
            sender_role: case.role("sender_role")?,
            room_id: case.str("room")?,
            fp_sender: case.str("fp_sender")?,
            fp_receiver: case.str("fp_receiver")?,
        },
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

/// The proof inputs of a case; `None` for a secret of the wrong length or a fingerprint that is
/// not 64 hex digits, which every proof answers with `null`.
fn proof_inputs<'a>(
    secret: &'a [u8],
    case: &Case,
    first: &str,
    second: &str,
) -> Result<Option<(PinSecret<'a>, Fingerprint, Fingerprint)>, String> {
    let (first, second) = (case.str(first)?, case.str(second)?);
    Ok(PinSecret::new(secret)
        .zip(Fingerprint::from_hex(first))
        .zip(Fingerprint::from_hex(second))
        .map(|((secret, first), second)| (secret, first, second)))
}

fn parent_proof(case: &Case) -> Result<Value, String> {
    let secret = case.secret()?;
    let inputs = proof_inputs(&secret, case, "fp_parent", "fp_baby")?;
    to_value(inputs.and_then(|(secret, parent, baby)| parent_proof_mac(&secret, &parent, &baby)))
}

fn baby_proof(case: &Case) -> Result<Value, String> {
    let secret = case.secret()?;
    let inputs = proof_inputs(&secret, case, "fp_baby", "fp_parent")?;
    to_value(inputs.and_then(|(secret, baby, parent)| baby_proof_mac(&secret, &baby, &parent)))
}

fn places_full(case: &Case) -> Result<Value, String> {
    let secret = case.secret()?;
    let inputs = proof_inputs(&secret, case, "fp_baby", "fp_parent")?;
    to_value(inputs.and_then(|(secret, baby, parent)| places_full_mac(&secret, &baby, &parent)))
}

fn places_outcome(case: &Case) -> Result<Value, String> {
    let secret = case.secret()?;
    let inputs = proof_inputs(&secret, case, "fp_baby", "fp_parent")?;
    let outcome = PlacesOutcome::from_name(case.str("outcome")?);
    to_value(
        inputs
            .zip(outcome)
            .and_then(|((secret, baby, parent), outcome)| {
                places_outcome_mac(&secret, outcome, &baby, &parent)
            }),
    )
}

/// Whether the presented `mac` verifies as the notice of `outcome` for the attempt: a tag of the
/// other outcome must not.
fn places_notice(case: &Case) -> Result<Value, String> {
    let expected = places_outcome(case)?;
    let valid = expected
        .as_str()
        .is_some_and(|e| macs_equal(e, case.str("mac").unwrap_or_default()));
    to_value(valid)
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
