//! The TCP listeners of the server: signaling, and in local mode the loopback UI.

use std::io;
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::candidates::Browser;
use crate::config::Config;
use crate::http::{AppState, Bridge, PageToken, WebUi, loopback_router, public_router};
use crate::hub::Hub;
use crate::lan::LanGate;

/// What the listeners of one mode produced.
pub(crate) struct Bound {
    pub(crate) signaling_addr: SocketAddr,
    pub(crate) ui_addrs: Vec<SocketAddr>,
    pub(crate) tasks: Vec<JoinHandle<()>>,
    /// Local mode: the LAN port that opens and closes with the keys.
    pub(crate) lan: Option<Arc<LanGate>>,
}

/// What every listener shares: the configuration, the hub and the shutdown signal.
pub(crate) struct Wiring<'a> {
    pub(crate) cfg: &'a Config,
    pub(crate) hub: Arc<Hub>,
    pub(crate) shutdown: watch::Receiver<bool>,
}

/// Serves `app` on `listener` until `shutdown` turns true.
pub(crate) fn serve(
    listener: TcpListener,
    app: Router,
    mut shutdown: watch::Receiver<bool>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let _ = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(async move {
            let _ = shutdown.wait_for(|stop| *stop).await;
        })
        .await;
    })
}

async fn bind(addr: SocketAddr, what: &str) -> io::Result<TcpListener> {
    TcpListener::bind(addr)
        .await
        .map_err(|e| io::Error::new(e.kind(), format!("cannot bind {what}: {e}")))
}

/// Whether binding `[::1]` failed because the host has no IPv6 loopback (as opposed to a conflict).
fn ipv6_loopback_unavailable(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::AddrNotAvailable | io::ErrorKind::Unsupported
    ) || e.raw_os_error() == Some(97) // EAFNOSUPPORT on Linux: IPv6 compiled out or disabled
}

/// `localhost` may resolve to ::1 first. Hosts without IPv6 loopback skip it; any other failure
/// (another process already holds the port) is an error, so a foreign page cannot answer for
/// `localhost` and phish the key hand-over.
async fn bind_ui_ipv6(port: u16) -> io::Result<Option<TcpListener>> {
    match TcpListener::bind(SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), port)).await {
        Ok(listener) => Ok(Some(listener)),
        Err(e) if ipv6_loopback_unavailable(&e) => Ok(None),
        Err(e) => Err(io::Error::new(
            e.kind(),
            format!("cannot bind the UI port on [::1]: {e}"),
        )),
    }
}

impl Wiring<'_> {
    fn state(&self, web: Option<WebUi>, loopback_port: Option<u16>) -> AppState {
        let limits = &self.cfg.limits;
        AppState {
            hub: self.hub.clone(),
            origins: Arc::new(limits.allowed_origins.clone()),
            trust_proxy: limits.trust_proxy,
            trusted_hops: limits.trusted_proxy_hops,
            max_message_bytes: self.cfg.relay_config().max_frame_bytes,
            shutdown: self.shutdown.clone(),
            web,
            loopback_port,
            lan: None,
            bridge: None,
            candidates: None,
            page_token: None,
        }
    }

    fn serve(&self, listener: TcpListener, app: Router) -> JoinHandle<()> {
        serve(listener, app, self.shutdown.clone())
    }

    async fn bind_signaling(&self) -> io::Result<TcpListener> {
        let cli = &self.cfg.cli;
        bind(SocketAddr::new(cli.bind, cli.port), "the signaling port").await
    }

    /// Public mode: signaling, health and the optional UI on one listener.
    pub(crate) async fn public(&self, web: Option<WebUi>) -> io::Result<Bound> {
        let listener = self.bind_signaling().await?;
        let signaling_addr = listener.local_addr()?;
        let app = public_router(self.state(web, None));
        Ok(Bound {
            signaling_addr,
            ui_addrs: Vec::new(),
            tasks: vec![self.serve(listener, app)],
            lan: None,
        })
    }

    /// Local mode: the UI and key registration on loopback only; the LAN signaling port is not
    /// bound here but by the first registered key (see `lan`).
    pub(crate) async fn local(&self, web: Option<WebUi>) -> io::Result<Bound> {
        let cli = &self.cfg.cli;
        let bind = SocketAddr::new(cli.bind, cli.port);
        let lan = Arc::new(LanGate::new(self.state(None, None), bind, self.cfg));
        let (ui_addrs, mut tasks) = self.loopback_ui(web, &lan).await?;
        tasks.push(lan.spawn_sweeper(self.shutdown.clone()));
        Ok(Bound {
            signaling_addr: bind,
            ui_addrs,
            tasks,
            lan: Some(lan),
        })
    }

    /// The token of this run: the test seam's, else a fresh one. Without randomness local mode does
    /// not start, because a loopback API without its token would be open to every local process.
    fn page_token(&self) -> io::Result<PageToken> {
        match &self.cfg.page_token {
            Some(fixed) => Ok(PageToken::fixed(fixed)),
            None => PageToken::generate().ok_or_else(|| {
                io::Error::other("cannot draw the page token from the system generator")
            }),
        }
    }

    async fn loopback_ui(
        &self,
        web: Option<WebUi>,
        lan: &Arc<LanGate>,
    ) -> io::Result<(Vec<SocketAddr>, Vec<JoinHandle<()>>)> {
        let ui_port = self.cfg.cli.ui_port;
        let v4 = bind(
            SocketAddr::new(IpAddr::from([127, 0, 0, 1]), ui_port),
            "the UI port",
        )
        .await?;
        let port = v4.local_addr()?.port();
        let mut addrs = vec![v4.local_addr()?];
        let mut state = self.state(web, Some(port));
        state.lan = Some(lan.clone());
        state.bridge = Some(Arc::new(Bridge::new(
            self.cfg.cli.port,
            self.cfg.lan_allow_loopback,
            Duration::from_millis(self.cfg.limits.ping_interval_ms),
        )));
        state.candidates = self.cfg.discovery.clone().map(Browser::new);
        state.page_token = Some(Arc::new(self.page_token()?));
        let app = loopback_router(state);
        let mut tasks = vec![self.serve(v4, app.clone())];
        if let Some(v6) = bind_ui_ipv6(port).await? {
            addrs.push(v6.local_addr()?);
            tasks.push(self.serve(v6, app));
        }
        Ok((addrs, tasks))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_missing_ipv6_loopback_is_skipped_not_a_port_conflict() {
        assert!(ipv6_loopback_unavailable(&io::Error::from(
            io::ErrorKind::AddrNotAvailable
        )));
        assert!(ipv6_loopback_unavailable(&io::Error::from_raw_os_error(97)));
        assert!(!ipv6_loopback_unavailable(&io::Error::from(
            io::ErrorKind::AddrInUse
        )));
        assert!(!ipv6_loopback_unavailable(&io::Error::from(
            io::ErrorKind::PermissionDenied
        )));
    }
}
