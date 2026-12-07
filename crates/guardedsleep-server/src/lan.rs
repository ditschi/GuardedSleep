//! The LAN signaling port of local mode (ADR-021 section 1, `add-offline-lan` hardening): it
//! exists only while at least one pairing's admission key is registered, so a laptop with the app
//! open but no pairing listens on nothing.
//!
//! The registration lifecycle is the only signal there is: `PUT /admission/<handle>` opens the
//! port, the `DELETE` of the last handle closes it. The loopback API has no "page went away"
//! signal (no heartbeat, no key lifetime), so a closed tab keeps the port open until the page
//! deletes its keys on unload or the process ends; adding a lease would be a protocol change.

use std::collections::HashSet;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::sync::{Mutex, watch};
use tokio::task::JoinHandle;

use crate::http::{AppState, lan_router};
use crate::listeners::serve;

/// How long closing waits for sockets to leave before the listener task is cut off.
const CLOSE_GRACE: Duration = Duration::from_secs(2);

struct Open {
    /// Ends the sessions on this listener and its graceful shutdown.
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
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
    inner: Mutex<Inner>,
}

impl LanGate {
    pub(crate) fn new(base: AppState, bind: SocketAddr, allow_loopback_peers: bool) -> Self {
        Self {
            base,
            bind,
            allow_loopback_peers,
            inner: Mutex::new(Inner::default()),
        }
    }

    /// A key was registered under `handle`: binds the port if this is the first one. The caller
    /// withdraws the key again when this fails, so a refused bind leaves nothing half-registered.
    pub(crate) async fn key_added(&self, handle: &str) -> io::Result<()> {
        let mut g = self.inner.lock().await;
        if g.open.is_none() {
            g.open = Some(self.open().await?);
        }
        g.handles.insert(handle.to_owned());
        Ok(())
    }

    /// The key of `handle` is gone: closes the port with the last one.
    pub(crate) async fn key_removed(&self, handle: &str) {
        let mut g = self.inner.lock().await;
        g.handles.remove(handle);
        if g.handles.is_empty()
            && let Some(open) = g.open.take()
        {
            close(open).await;
        }
    }

    /// Closes the port whatever keys are left (server shutdown).
    pub(crate) async fn close(&self) {
        let mut g = self.inner.lock().await;
        g.handles.clear();
        if let Some(open) = g.open.take() {
            close(open).await;
        }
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
        })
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
