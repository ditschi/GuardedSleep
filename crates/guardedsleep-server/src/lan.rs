//! The LAN signaling port of local mode (ADR-021 section 1, `add-offline-lan` hardening): it
//! exists only while at least one pairing's admission key is registered, so a laptop with the app
//! open but no pairing listens on nothing.
//!
//! `PUT /admission/<handle>` opens the port, the `DELETE` of the last handle closes it. A page
//! that died without deleting its keys is covered by the page lease (`lease`): the same `PUT`
//! renews it, and a key not renewed for 30 s is dropped like a `DELETE` by a sweeper task that
//! runs with the loopback listener. The lease is timed here only; nothing of it is on the LAN wire.

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use guardedsleep_core::pairing::AdmissionKey;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::{Mutex, watch};
use tokio::task::JoinHandle;

use crate::config::{Config, LanAddressSource};
use crate::discovery::{self, Discovery};
use crate::http::{AppState, lan_router};
use crate::hub::KeyError;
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
    /// The private address found when this opening happened: the interface list is read once per
    /// opening, so the invite, the advertisement and the browse all name the same address.
    address: Option<IpAddr>,
}

#[derive(Default)]
struct Inner {
    open: Option<Open>,
}

/// Why a registration was refused.
pub(crate) enum Refused {
    Key(KeyError),
    Bind,
}

pub(crate) struct LanGate {
    /// Hub and limits for the sessions on the LAN port; its shutdown receiver is replaced per open.
    base: AppState,
    bind: SocketAddr,
    allow_loopback_peers: bool,
    address: LanAddressSource,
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
    /// none when the machine has no suitable address. While the port is open this is the address
    /// of that opening; otherwise it is looked up now.
    pub(crate) async fn report(&self) -> Option<(String, u16)> {
        let address = match &self.inner.lock().await.open {
            Some(open) => open.address,
            None => self.detect().await,
        };
        address.map(|ip| (ip.to_string(), self.bind.port()))
    }

    /// Looks the address up. The lookup is a few syscalls, kept off the async workers.
    async fn detect(&self) -> Option<IpAddr> {
        match self.address {
            LanAddressSource::Fixed(ip) => lan_address::accept(ip),
            LanAddressSource::NoAddress => None,
            LanAddressSource::Detect => tokio::task::spawn_blocking(lan_address::detect)
                .await
                .ok()
                .flatten(),
        }
    }

    /// Registers the key under `handle` and binds the port if this is the first one, all under the
    /// `inner` lock that the sweeper takes too: a `PUT` that renews a key whose lease is about to
    /// run out can no more lose the key to the sweeper than a fresh one. A refused bind leaves
    /// nothing half-registered (the page sees a failure, not a pairing nobody can reach).
    pub(crate) async fn register(&self, handle: &str, key: AdmissionKey) -> Result<(), Refused> {
        let mut g = self.inner.lock().await;
        self.base
            .hub
            .set_admission_key(handle, key)
            .map_err(Refused::Key)?;
        if g.open.is_none() {
            match self.open().await {
                Ok(open) => g.open = Some(open),
                Err(_) => {
                    self.base.hub.remove_admission_key(handle);
                    return Err(Refused::Bind);
                }
            }
        }
        // Also the renewal: the page repeats this call about every 10 s.
        self.leases.renew(handle);
        Ok(())
    }

    /// The key of `handle` is gone: closes the port with the last one.
    pub(crate) async fn key_removed(&self, handle: &str) {
        let mut g = self.inner.lock().await;
        self.leases.release(handle);
        if self.leases.is_empty()
            && let Some(open) = g.open.take()
        {
            self.shut(open).await;
        }
    }

    /// Closes the port whatever keys are left (server shutdown).
    pub(crate) async fn close(&self) {
        let mut g = self.inner.lock().await;
        self.leases.clear();
        if let Some(open) = g.open.take() {
            self.shut(open).await;
        }
    }

    /// Drops the keys whose lease ran out, exactly like a `DELETE` each. The staleness is judged
    /// under the `inner` lock, after any `register` in flight has renewed its key.
    async fn drop_expired(&self) {
        let mut g = self.inner.lock().await;
        for handle in self.leases.take_expired() {
            self.base.hub.remove_admission_key(&handle);
        }
        if self.leases.is_empty()
            && let Some(open) = g.open.take()
        {
            self.shut(open).await;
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
        // The port binds to `--bind` (all interfaces by default), not to the one detected private
        // address (review M7, decided against): the address can change while a session runs (Wi-Fi
        // roaming, DHCP), and a socket on the old address would silently stop serving the pairing,
        // while the detected address is only a guess of which interface the other device uses.
        // The exposure is cut where it matters instead: `lan_guard` refuses every peer that is not
        // an RFC 1918 or ULA address and every request with an `Origin`, the relay admits nobody
        // without the key's challenge answer, and the spec ("Local mode hardening") promises the
        // port only while a key is registered. `--bind <address>` narrows it for whoever wants to.
        let listener = TcpListener::bind(self.bind).await.map_err(|e| {
            io::Error::new(e.kind(), format!("cannot bind the signaling port: {e}"))
        })?;
        let address = self.detect().await;
        let (stop, stopped) = watch::channel(false);
        let mut state = self.base.clone();
        state.shutdown = stopped.clone();
        let app = lan_router(state, self.allow_loopback_peers);
        Ok(Open {
            stop,
            task: serve(listener, app, stopped),
            token: self.advertise(address).await,
            address,
        })
    }

    /// Advertises the listener by mDNS under a fresh random name, for the default-route private
    /// address only. Best effort: without it the stored address and port still work.
    async fn advertise(&self, address: Option<IpAddr>) -> Option<String> {
        let discovery = self.discovery.as_ref()?;
        let listener = SocketAddr::new(address?, self.bind.port());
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
