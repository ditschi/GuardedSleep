//! Cases of the relay admission: the key, the MAC and its verification.

use serde_json::Value;

use super::Handler;
use super::case::{Case, to_value};
use crate::pairing::{AdmissionKey, admission_mac, derive_admission_key, verify_admission};
use crate::protocol::Role;

pub(super) const KINDS: &[(&str, Handler)] = &[
    ("admission_key", admission_key),
    ("admission_mac", admission_mac_case),
    ("admission_verify", admission_verify),
];

fn admission_key(case: &Case) -> Result<Value, String> {
    to_value(derive_admission_key(&case.psk()?).to_b64url())
}

/// The key and role both admission cases start from.
fn key_and_role(case: &Case) -> Result<(AdmissionKey, Role), String> {
    let key = AdmissionKey::from_b64url(case.str("key_b64url")?).ok_or("bad key")?;
    Ok((key, case.role("role")?))
}

fn admission_mac_case(case: &Case) -> Result<Value, String> {
    let (key, role) = key_and_role(case)?;
    to_value(admission_mac(
        &key,
        case.str("nonce")?,
        role,
        case.str("room")?,
    ))
}

fn admission_verify(case: &Case) -> Result<Value, String> {
    let (key, role) = key_and_role(case)?;
    to_value(verify_admission(
        &key,
        case.str("nonce")?,
        role,
        case.str("room")?,
        case.str("mac")?,
    ))
}
