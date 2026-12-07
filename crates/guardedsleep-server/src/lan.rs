//! The LAN signaling port of local mode (ADR-021 section 1, `add-offline-lan` hardening): it
//! exists only while at least one pairing's admission key is registered, so a laptop with the app
//! open but no pairing listens on nothing.
//!
//! `PUT /admission/<handle>` opens the port, the `DELETE` of the last handle closes it. A page
//! that died without deleting its keys is covered by the page lease (`lease`): the same `PUT`
//! renews it, and a key not renewed for 30 s is dropped like a `DELETE` by a sweeper task that
//! runs with the loopback listener. The lease is timed here only; nothing of it is on the LAN wire.

use std::collections::HashSet;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::{Mutex, watch};
use tokio::task::JoinHandle;

use crate::config::Config;
use crate::discovery::{self, Discovery};
use crate::http::{AppState, lan_router};
use crate::lan_address;
use crate::lease::Leases;
use crate::listeners::serve;

/// How long closing waits for sockets to leave before the listener task is cut off.
const CLOSE_GRACE: Duration = Duration::from_secs(2);

struct Open {
    /// Ends the sessions on this listener and its graceful shutdown.
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
    /// Instance name of the mDNS service of this opening, if one is advertised.
    token: Option<String>,
}

#[derive(Default)]
struct Inner {
    handles: HashSet<String>,
    open: Option<Open>,
}

pub(crate) struct LanGate {
    /// Hub and limits for the sessions on the LAN port; its shutdown receiver is replaced per open.
    base: AppState,
    bind: SocketAddr,
    allow_loopback_peers: bool,
    /// Test seam: a fixed answer for `GET /lan` instead of the host's default route.
    address: Option<Option<IpAddr>>,
    inner: Mutex<Inner>,
    leases: Leases,
    /// mDNS, when the server was given one (local mode of the binary).
    discovery: Option<Arc<dyn Discovery>>,
}

impl LanGate {
    /// `cfg` supplies the test seams and the lease timing.
    pub(crate) fn new(base: AppState, bind: SocketAddr, cfg: &Config) -> Self {
        Self {
            base,
            bind,
            allow_loopback_peers: cfg.lan_allow_loopback,
            address: cfg.lan_address,
            inner: Mutex::new(Inner::default()),
            leases: Leases::new(cfg.lease.clone()),
            discovery: cfg.discovery.clone(),
        }
    }

    /// The private address a PC baby shows in its invite, with the LAN port this gate binds, or
    /// none when the machine has no suitable address. The lookup is a few syscalls, kept off the
    /// async workers.
    pub(crate) async fn report(&self) -> Option<(String, u16)> {
        let address = match self.address {
            Some(fixed) => fixed.and_then(lan_address::accept),
            None => tokio::task::spawn_blocking(lan_address::detect)
                .await
                .ok()
                .flatten(),
        };
        address.map(|ip| (ip.to_string(), self.bind.port()))
    }

    /// A key was registered under `handle`: binds the port if this is the first one. The caller
    /// withdraws the key again when this fails, so a refused bind leaves nothing half-registered.
    pub(crate) async fn key_added(&self, handle: &str) -> io::Result<()> {
        let mut g = self.inner.lock().await;
        if g.open.is_none() {
            g.open = Some(self.open().await?);
        }
        g.handles.insert(handle.to_owned());
        // Also the renewal: the page repeats this call about every 10 s.
        self.leases.renew(handle);
        Ok(())
    }

    /// The key of `handle` is gone: closes the port with the last one.
    pub(crate) async fn key_removed(&self, handle: &str) {
        let mut g = self.inner.lock().await;
        self.leases.release(handle);
        g.handles.remove(handle);
        if g.handles.is_empty()
            && let Some(open) = g.open.take()
        {
            self.shut(open).await;
        }
    }

    /// Closes the port whatever keys are left (server shutdown).
    pub(crate) async fn close(&self) {
        let mut g = self.inner.lock().await;
        for handle in g.handles.drain() {
            self.leases.release(&handle);
        }
        if let Some(open) = g.open.take() {
            self.shut(open).await;
        }
    }

    /// Drops the keys whose lease ran out, exactly like a `DELETE` each.
    async fn drop_expired(&self) {
        for handle in self.leases.take_expired() {
            self.base.hub.remove_admission_key(&handle);
            self.key_removed(&handle).await;
        }
    }

    /// The sweeper task: checks the leases every sweep interval until `stop` turns true. A
    /// renewal that lands just after a drop re-registers the key with the next `PUT`, so a
    /// stalled page heals itself.
    pub(crate) fn spawn_sweeper(
        self: &Arc<Self>,
        mut stop: watch::Receiver<bool>,
    ) -> JoinHandle<()> {
        let gate = self.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(gate.leases.sweep_interval());
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tokio::select! {
                    _ = interval.tick() => gate.drop_expired().await,
                    _ = stop.changed() => return,
                }
            }
        })
    }

    async fn open(&self) -> io::Result<Open> {
        let listener = TcpListener::bind(self.bind).await.map_err(|e| {
            io::Error::new(e.kind(), format!("cannot bind the signaling port: {e}"))
        })?;
        let (stop, stopped) = watch::channel(false);
        let mut state = self.base.clone();
        state.shutdown = stopped.clone();
        let app = lan_router(state, self.allow_loopback_peers);
        Ok(Open {
            stop,
            task: serve(listener, app, stopped),
            token: self.advertise().await,
        })
    }

    /// Advertises the listener by mDNS under a fresh random name, for the default-route private
    /// address only. Best effort: without it the stored address and port still work.
    async fn advertise(&self) -> Option<String> {
        let discovery = self.discovery.as_ref()?;
        let (host, port) = self.report().await?;
        let listener = SocketAddr::new(host.parse().ok()?, port);
        let token = discovery::session_token()?;
        discovery.advertise(&token, listener).ok()?;
        Some(token)
    }

    /// Withdraws the service, then stops the listener.
    async fn shut(&self, open: Open) {
        if let (Some(d), Some(token)) = (&self.discovery, &open.token) {
            d.withdraw(token);
        }
        close(open).await;
    }
}

async fn close(open: Open) {
    let _ = open.stop.send(true);
    let mut task = open.task;
    if tokio::time::timeout(CLOSE_GRACE, &mut task).await.is_err() {
        // A socket that ignores the close must not keep the listener (and the port) alive.
        task.abort();
        let _ = task.await;
    }
}
