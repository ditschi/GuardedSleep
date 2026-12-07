//! `GET /lan`: the PC baby's one private address and the LAN signaling port (loopback only).
//!
//! 404 when the machine has no suitable address (no default route, only Docker/VPN/link-local
//! ones): the page then shows no LAN address instead of a wrong one. The answer is the LAN
//! address of the machine, so it carries `no-store` and is only given behind the Host/Origin guard
//! of the loopback listener.

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use super::AppState;
use super::response::{text, with_security_headers};

pub(super) async fn lan_info(State(st): State<AppState>) -> Response {
    let Some(lan) = &st.lan else {
        return text(StatusCode::NOT_FOUND, "no LAN address\n");
    };
    match lan.report().await {
        Some((host, port)) => {
            let body = serde_json::json!({ "host": host, "port": port }).to_string();
            let res = (
                [
                    (header::CONTENT_TYPE, "application/json"),
                    (header::CACHE_CONTROL, "no-store"),
                ],
                body,
            )
                .into_response();
            with_security_headers(res)
        }
        None => text(StatusCode::NOT_FOUND, "no LAN address\n"),
    }
}
