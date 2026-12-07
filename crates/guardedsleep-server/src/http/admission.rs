//! `PUT` and `DELETE /admission/<handle>`: the loopback hand-over of a pairing's admission key.
//!
//! The handle is only a label for registering and removing the key (the web UI and the phone app
//! derive one per pairing); it never crosses the LAN, because the joiner names no room and the
//! relay finds the pairing from the key that verifies its answer. At most four pairings fit; a
//! fifth `PUT` is answered with 507 (Insufficient Storage): the relay's key table is full, the
//! request itself is fine, and removing a key with `DELETE` makes room.

use axum::body::Bytes;
use axum::extract::{Path as UrlPath, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use guardedsleep_core::pairing::AdmissionKey;

use super::AppState;
use super::response::text;
use crate::hub::KeyError;
use crate::lan::Refused;

/// Handles are 22 base64url characters (a 128-bit HKDF output), like the old room ids.
const ROOM_ID_LEN: usize = 22;

fn is_handle(handle: &str) -> bool {
    handle.len() == ROOM_ID_LEN
        && handle
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// `PUT /admission/<handle>` with the base64url admission key as the body (loopback only). Idempotent
/// for the same key; a different key for a known handle is refused until `DELETE`.
pub(super) async fn register_key(
    State(st): State<AppState>,
    UrlPath(handle): UrlPath<String>,
    body: Bytes,
) -> Response {
    let key = std::str::from_utf8(&body)
        .ok()
        .and_then(AdmissionKey::from_b64url);
    let (Some(key), true) = (key, is_handle(&handle)) else {
        return text(StatusCode::BAD_REQUEST, "bad handle or key\n");
    };
    let result = match &st.lan {
        Some(lan) => lan.register(&handle, key).await,
        None => st.hub.set_admission_key(&handle, key).map_err(Refused::Key),
    };
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(Refused::Key(KeyError::Conflict)) => {
            text(StatusCode::CONFLICT, "handle has another key\n")
        }
        Err(Refused::Key(KeyError::Full)) => {
            text(StatusCode::INSUFFICIENT_STORAGE, "too many pairings\n")
        }
        Err(Refused::Bind) => text(
            StatusCode::SERVICE_UNAVAILABLE,
            "cannot open the LAN port\n",
        ),
    }
}

pub(super) async fn unregister_key(
    State(st): State<AppState>,
    UrlPath(handle): UrlPath<String>,
) -> Response {
    st.hub.remove_admission_key(&handle);
    if let Some(lan) = &st.lan {
        lan.key_removed(&handle).await;
    }
    StatusCode::NO_CONTENT.into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_are_22_base64url_characters() {
        assert!(is_handle("AAAAAAAAAAAAAAAAAAAAAA"));
        assert!(!is_handle("short"));
        assert!(!is_handle("AAAAAAAAAAAAAAAAAAAAA+"));
    }
}
