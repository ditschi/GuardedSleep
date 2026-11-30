//! Cases of the relay admission: the key, the MAC and its verification.

use serde_json::Value;

use super::Handler;
use super::case::{Case, to_value};
use crate::pairing::{
    AdmissionChallenge, AdmissionKey, admission_mac, derive_admission_key, verify_admission,
};

pub(super) const KINDS: &[(&str, Handler)] = &[
    ("admission_key", admission_key),
    ("admission_mac", admission_mac_case),
    ("admission_verify", admission_verify),
];

fn admission_key(case: &Case) -> Result<Value, String> {
    to_value(derive_admission_key(&case.psk()?).to_b64url())
}

/// The key and the challenge both admission cases start from.
fn key_and_challenge<'a>(
    case: &'a Case<'a>,
) -> Result<(AdmissionKey, AdmissionChallenge<'a>), String> {
    let key = AdmissionKey::from_b64url(case.str("key_b64url")?).ok_or("bad key")?;
    let challenge = AdmissionChallenge {
        nonce: case.str("nonce")?,
        role: case.role("role")?,
        room_id: case.str("room")?,
    };
    Ok((key, challenge))
}

fn admission_mac_case(case: &Case) -> Result<Value, String> {
    let (key, challenge) = key_and_challenge(case)?;
    to_value(admission_mac(&key, &challenge))
}

fn admission_verify(case: &Case) -> Result<Value, String> {
    let (key, challenge) = key_and_challenge(case)?;
    to_value(verify_admission(&key, &challenge, case.str("mac")?))
}
