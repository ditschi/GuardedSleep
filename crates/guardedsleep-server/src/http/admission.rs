//! `PUT` and `DELETE /admission/<room>`: the loopback hand-over of a room's admission key.

use axum::body::Bytes;
use axum::extract::{Path as UrlPath, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use guardedsleep_core::pairing::AdmissionKey;

use super::AppState;
use super::response::text;
use crate::hub::KeyError;

/// Room ids of v3 rooms: 22 base64url characters (128-bit HKDF output).
const ROOM_ID_LEN: usize = 22;

fn is_v3_room_id(room: &str) -> bool {
    room.len() == ROOM_ID_LEN
        && room
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// `PUT /admission/<room>` with the base64url admission key as the body (loopback only). Idempotent
/// for the same key; a different key for a known room is refused until `DELETE`.
pub(super) async fn register_key(
    State(st): State<AppState>,
    UrlPath(room): UrlPath<String>,
    body: Bytes,
) -> Response {
    let key = std::str::from_utf8(&body)
        .ok()
        .and_then(AdmissionKey::from_b64url);
    let (Some(key), true) = (key, is_v3_room_id(&room)) else {
        return text(StatusCode::BAD_REQUEST, "bad room or key\n");
    };
    match st.hub.set_admission_key(&room, key) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(KeyError::Conflict) => text(StatusCode::CONFLICT, "room has another key\n"),
        Err(KeyError::Full) => text(StatusCode::SERVICE_UNAVAILABLE, "too many rooms\n"),
    }
}

pub(super) async fn unregister_key(
    State(st): State<AppState>,
    UrlPath(room): UrlPath<String>,
) -> Response {
    st.hub.remove_admission_key(&room);
    StatusCode::NO_CONTENT.into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_ids_are_22_base64url_characters() {
        assert!(is_v3_room_id("AAAAAAAAAAAAAAAAAAAAAA"));
        assert!(!is_v3_room_id("short"));
        assert!(!is_v3_room_id("AAAAAAAAAAAAAAAAAAAAA+"));
    }
}
