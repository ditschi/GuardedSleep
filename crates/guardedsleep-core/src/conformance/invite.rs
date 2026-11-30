//! Cases of the invite codec.

use serde_json::{Value, json};

use super::Handler;
use super::case::Case;
use crate::invite::{InviteMailbox, build_invite, parse_invite};
use crate::pairing::encode_psk;

pub(super) const KINDS: &[(&str, Handler)] = &[
    ("parse_invite", parse_invite_case),
    ("build_invite", build_invite_case),
];

fn parse_invite_case(case: &Case) -> Result<Value, String> {
    let now = case.uint("now_epoch_s")?;
    Ok(
        match parse_invite(case.str("text")?, now, case.dev_loopback()) {
            Ok(inv) => json!({ "ok": {
            "psk_b64url": encode_psk(inv.psk()),
            "mailboxes": inv.mailboxes,
            "expires_at_epoch_s": inv.expires_at_epoch_s,
        } }),
            Err(e) => json!({ "error": e.as_str() }),
        },
    )
}

fn build_invite_case(case: &Case) -> Result<Value, String> {
    let psk = case.psk()?;
    let mailboxes: Vec<InviteMailbox> = serde_json::from_value(
        case.0
            .get("mailboxes")
            .cloned()
            .ok_or("missing mailboxes")?,
    )
    .map_err(|e| e.to_string())?;
    let expires = case.uint("expires_at_epoch_s")?;
    Ok(
        match build_invite(&psk, &mailboxes, expires, case.dev_loopback()) {
            Ok(text) => json!({ "ok": text }),
            Err(e) => json!({ "error": e.as_str() }),
        },
    )
}
