//! The v4 invite: parsing, building and the "only local" filter, as JSON.

use wasm_bindgen::prelude::*;

/// Parses a scanned or pasted v4 invite. Returns JSON, `{"type":"ok","psk_b64url":..,"mailboxes":
/// [{"kind":"relay"|"lan","url":..}],"expires_at_epoch_s":..}` or `{"type":"error","error":
/// "not_our_code"|"incomplete_paste"|"expired"}`; the `packages/core-wasm` wrapper turns it into a
/// typed result. `now_epoch_s` is wall-clock seconds; `allow_dev_loopback` is for dev builds only.
#[wasm_bindgen(js_name = parseInvite)]
pub fn parse_invite(text: &str, now_epoch_s: f64, allow_dev_loopback: bool) -> String {
    match guardedsleep_core::invite::parse_invite(
        text,
        now_epoch_s.max(0.0) as u64,
        allow_dev_loopback,
    ) {
        Ok(inv) => serde_json::json!({
            "type": "ok",
            "psk_b64url": guardedsleep_core::pairing::encode_psk(inv.psk()),
            "mailboxes": inv.mailboxes,
            "expires_at_epoch_s": inv.expires_at_epoch_s,
        }),
        Err(e) => serde_json::json!({ "type": "error", "error": e.as_str() }),
    }
    .to_string()
}

/// Builds the v4 invite text from a JSON array of `{"kind","url"}` mailboxes (the
/// `packages/core-wasm` wrapper passes typed values). Throws the snake_case error key if the inputs
/// are not a valid invite or the protected entries alone exceed the size budget.
#[wasm_bindgen(js_name = buildInvite)]
pub fn build_invite(
    psk: &[u8],
    mailboxes_json: &str,
    expires_at_epoch_s: f64,
    allow_dev_loopback: bool,
) -> Result<String, JsError> {
    let mailboxes: Vec<guardedsleep_core::invite::InviteMailbox> =
        serde_json::from_str(mailboxes_json).map_err(|_| JsError::new("not_our_code"))?;
    guardedsleep_core::invite::build_invite(
        psk,
        &mailboxes,
        expires_at_epoch_s.max(0.0) as u64,
        allow_dev_loopback,
    )
    .map_err(|e| JsError::new(e.as_str()))
}

/// "Only same Wi-Fi or my own server" for a new invite: a JSON array of `{"kind","url"}` mailboxes
/// without the relay entries whose host is `project_host`. Throws `not_our_code` for bad JSON.
#[wasm_bindgen(js_name = filterOnlyLocal)]
pub fn filter_only_local(mailboxes_json: &str, project_host: &str) -> Result<String, JsError> {
    let mailboxes: Vec<guardedsleep_core::invite::InviteMailbox> =
        serde_json::from_str(mailboxes_json).map_err(|_| JsError::new("not_our_code"))?;
    let kept = guardedsleep_core::invite::filter_only_local(&mailboxes, Some(project_host));
    serde_json::to_string(&kept).map_err(|_| JsError::new("not_our_code"))
}
