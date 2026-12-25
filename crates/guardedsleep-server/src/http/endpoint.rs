//! The one handler behind every path: a WebSocket upgrade for signaling, else `/healthz`, the
//! static web UI or a banner.

use std::net::SocketAddr;

use axum::extract::ws::WebSocketUpgrade;
use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use tower::ServiceExt;

use super::origin::{client_ip, forwarded_for, origin_allowed};
use super::response::{text, with_security_headers};
use super::session::session;
use super::{AppState, WebUi};

/// Where `/source` sends users who interact with this server over a network (AGPL-3.0 §13,
/// https://www.gnu.org/licenses/agpl-3.0.html#section13). An operator of a modified server points
/// this at the source of that version.
const SOURCE_URL: &str = "https://github.com/ditschi/GuardedSleep";

pub(super) async fn endpoint(
    State(st): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    ws: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
    req: Request,
) -> Response {
    match ws {
        Ok(ws) => upgrade(st, peer, ws, &req),
        Err(_) => plain(st, req).await,
    }
}

/// Accepts the WebSocket if its origin is allowed; the session runs on the upgraded socket.
fn upgrade(st: AppState, peer: SocketAddr, ws: WebSocketUpgrade, req: &Request) -> Response {
    let origin = req
        .headers()
        .get(header::ORIGIN)
        .and_then(|o| o.to_str().ok());
    if !origin_allowed(&st.origins, origin) {
        return text(StatusCode::FORBIDDEN, "origin not allowed\n");
    }
    let ip = client_ip(peer.ip(), &forwarded_for(req.headers()), st.proxy_policy());
    let max = st.max_message_bytes;
    ws.max_message_size(max)
        .max_frame_size(max)
        .on_upgrade(move |socket| session(socket, st, ip))
}

/// Everything that is not a WebSocket: the health probe, the source offer, the static UI or the
/// banner.
async fn plain(st: AppState, req: Request) -> Response {
    let path = req.uri().path();
    if path == "/healthz" || path.ends_with("/healthz") {
        return text(StatusCode::OK, "ok\n");
    }
    // Under any prefix, like `/healthz`: a reverse proxy may forward `/signaling/source` as is.
    if path == "/source" || path.ends_with("/source") {
        return Redirect::to(SOURCE_URL).into_response();
    }
    match st.web {
        Some(web) => serve_web(web, req).await,
        None => text(StatusCode::OK, "GuardedSleep signaling\n"),
    }
}

async fn serve_web(web: WebUi, req: Request) -> Response {
    match web.files.oneshot(req).await {
        Ok(res) => {
            let mut res = with_security_headers(res.into_response());
            res.headers_mut()
                .insert(header::CONTENT_SECURITY_POLICY, web.csp);
            res
        }
        Err(never) => match never {},
    }
}
