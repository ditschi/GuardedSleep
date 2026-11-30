//! Parsing a scanned or pasted invite.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Map, Value};
use zeroize::Zeroizing;

use super::InviteMailbox;
use super::grammar::parse_entry;
use super::model::Invite;
use super::{INVITE_VERSION, InviteError, MAX_INVITE_BYTES, MAX_MAILBOXES, PSK_LEN};

/// Parses a scanned QR text or a pasted code. Surrounding whitespace is ignored. `now_epoch_s` is
/// the platform's wall clock in epoch seconds; an invite is expired when `x <= now_epoch_s`.
pub fn parse_invite(
    text: &str,
    now_epoch_s: u64,
    allow_dev_loopback: bool,
) -> Result<Invite, InviteError> {
    let obj = invite_object(text)?;
    if obj.get("v").and_then(Value::as_u64) != Some(INVITE_VERSION) {
        return Err(InviteError::NotOurCode);
    }
    let psk = psk_field(&obj)?;
    let mailboxes = mailboxes_field(&obj, allow_dev_loopback)?;
    let expires_at_epoch_s = obj
        .get("x")
        .and_then(Value::as_u64)
        .filter(|x| *x > 0)
        .ok_or(InviteError::NotOurCode)?;
    if expires_at_epoch_s <= now_epoch_s {
        return Err(InviteError::Expired);
    }
    Ok(Invite {
        psk,
        mailboxes,
        expires_at_epoch_s,
    })
}

/// The JSON object of the text. Empty text, or JSON-looking text that does not parse (most likely
/// cut off while copying), is an incomplete paste; anything else that is no object is not ours.
fn invite_object(text: &str) -> Result<Map<String, Value>, InviteError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(InviteError::IncompletePaste);
    }
    if trimmed.len() > MAX_INVITE_BYTES {
        return Err(InviteError::NotOurCode);
    }
    let value: Value = serde_json::from_str(trimmed).map_err(|_| {
        if trimmed.starts_with('{') {
            InviteError::IncompletePaste
        } else {
            InviteError::NotOurCode
        }
    })?;
    match value {
        Value::Object(obj) => Ok(obj),
        _ => Err(InviteError::NotOurCode),
    }
}

fn psk_field(obj: &Map<String, Value>) -> Result<Zeroizing<[u8; PSK_LEN]>, InviteError> {
    obj.get("k")
        .and_then(Value::as_str)
        .and_then(|k| URL_SAFE_NO_PAD.decode(k).ok())
        .map(Zeroizing::new)
        .and_then(|bytes| <[u8; PSK_LEN]>::try_from(bytes.as_slice()).ok())
        .map(Zeroizing::new)
        .ok_or(InviteError::NotOurCode)
}

fn mailboxes_field(
    obj: &Map<String, Value>,
    allow_dev_loopback: bool,
) -> Result<Vec<InviteMailbox>, InviteError> {
    obj.get("m")
        .and_then(Value::as_array)
        .filter(|a| (1..=MAX_MAILBOXES).contains(&a.len()))
        .and_then(|a| {
            a.iter()
                .map(|e| e.as_str().and_then(|e| parse_entry(e, allow_dev_loopback)))
                .collect::<Option<Vec<_>>>()
        })
        .ok_or(InviteError::NotOurCode)
}
