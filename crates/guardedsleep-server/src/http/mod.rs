//! HTTP surface: WebSocket signaling on any path, `/healthz`, `/source` (AGPL-3.0 §13), the
//! optional static web UI and, in local mode, the loopback-only admission-key registration.
//!
//! Like the Node server, WebSocket upgrades are accepted on any path so that a reverse proxy can
//! route e.g. `/signaling` here without stripping the prefix, and `/healthz` answers under any
//! prefix.

use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::HeaderValue;
use axum::middleware;
use axum::routing::{get, put};
use tokio::sync::watch;
use tower_http::services::{ServeDir, ServeFile};

use crate::candidates::Browser;
use crate::csp;
use crate::hub::Hub;
use crate::lan::LanGate;

mod admission;
mod bridge;
mod candidates;
mod endpoint;
mod lan_guard;
mod lan_info;
mod loopback;
mod origin;
mod page_token;
mod response;
mod session;

pub(crate) use origin::ProxyPolicy;
pub use origin::origin_allowed;

use admission::{register_key, unregister_key};
pub(crate) use bridge::Bridge;
use bridge::bridge;
use candidates::candidates;
use endpoint::endpoint;
use lan_guard::LanPolicy;
use lan_info::lan_info;
use loopback::guard;
pub use page_token::PageToken;

#[derive(Clone)]
pub struct AppState {
    pub hub: Arc<Hub>,
    pub origins: Arc<Vec<String>>,
    pub trust_proxy: bool,
    pub trusted_hops: usize,
    pub max_message_bytes: usize,
    pub shutdown: watch::Receiver<bool>,
    pub web: Option<WebUi>,
    /// Port of the loopback UI listener (local mode); enables the Host/Origin guard.
    pub loopback_port: Option<u16>,
    /// Opens and closes the LAN signaling port with the registered keys (loopback listener of
    /// local mode only).
    pub(crate) lan: Option<Arc<LanGate>>,
    /// The loopback bridge to LAN listeners (loopback listener of local mode only).
    pub(crate) bridge: Option<Arc<Bridge>>,
    /// The shared mDNS browse behind `GET /lan/candidates` (loopback listener of local mode, and
    /// only when the server has discovery).
    pub(crate) candidates: Option<Arc<Browser>>,
    /// The per-run token the loopback API requires (loopback listener of local mode only).
    pub(crate) page_token: Option<Arc<PageToken>>,
}

/// The static web UI and the Content-Security-Policy it is served with.
#[derive(Clone)]
pub struct WebUi {
    files: ServeDir<ServeFile>,
    csp: HeaderValue,
}

/// `extra_connect`: the WebSocket origins the web build allows besides the serving host.
pub fn static_service(dir: &Path, extra_connect: &[String]) -> WebUi {
    WebUi {
        files: ServeDir::new(dir).fallback(ServeFile::new(dir.join("index.html"))),
        // The origins were validated when they were loaded, so the value is plain visible ASCII.
        csp: HeaderValue::from_str(&csp::header_value(extra_connect))
            .unwrap_or_else(|_| HeaderValue::from_static("default-src 'none'")),
    }
}

impl AppState {
    pub(super) fn proxy_policy(&self) -> ProxyPolicy {
        ProxyPolicy {
            trust_proxy: self.trust_proxy,
            trusted_hops: self.trusted_hops,
        }
    }
}

/// Signaling plus health and (optionally) the static UI on one listener.
pub fn public_router(state: AppState) -> Router {
    Router::new().fallback(endpoint).with_state(state)
}

/// Loopback listener of local mode: Host/Origin guard, page token, key registration, UI and
/// signaling.
pub fn loopback_router(state: AppState) -> Router {
    Router::new()
        .route(
            "/admission/{handle}",
            put(register_key).delete(unregister_key),
        )
        .route("/lan", get(lan_info))
        .route("/lan/candidates", get(candidates))
        .route("/lan-bridge", get(bridge))
        .layer(DefaultBodyLimit::max(256))
        .fallback(endpoint)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            page_token::guard,
        ))
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

/// The LAN signaling listener of local mode: signaling only, behind the `Origin` and peer guard.
pub(crate) fn lan_router(state: AppState, allow_loopback_peers: bool) -> Router {
    let policy = LanPolicy {
        allow_loopback: allow_loopback_peers,
    };
    Router::new()
        .fallback(endpoint)
        .layer(middleware::from_fn_with_state(policy, lan_guard::guard))
        .with_state(state)
}
