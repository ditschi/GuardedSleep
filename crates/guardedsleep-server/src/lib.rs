//! GuardedSleep signaling server (ADR-020, ADR-021): axum and tokio around the sans-IO
//! `guardedsleep-relay`. It carries connection metadata only, never media, and never logs client
//! addresses (AGENTS.md section 7).

#![forbid(unsafe_code)]
// Untrusted HTTP, WebSocket and UDP input is parsed here: return errors instead of panicking
// (AGENTS.md section 5.3).
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod browser;
mod candidates;
pub mod config;
mod count;
pub mod csp;
pub mod discovery;
pub mod http;
pub mod hub;
mod lan;
mod lan_address;
pub mod lease;
mod listeners;
pub mod stun;
pub mod turn;

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::net::UdpSocket;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::config::{Cli, Config};
use crate::http::{WebUi, static_service};
use crate::hub::Hub;
use crate::lan::LanGate;
use crate::listeners::{Bound, Wiring};

/// How often the relay clock runs; bounds the accuracy of timeouts.
const TICK: Duration = Duration::from_millis(500);

pub struct RunningServer {
    /// The signaling listener. In local mode this is only the configured address: the port is
    /// bound while a pairing key is registered and closed otherwise.
    pub signaling_addr: SocketAddr,
    /// Loopback UI listeners of local mode (IPv4, plus IPv6 where available).
    pub ui_addrs: Vec<SocketAddr>,
    pub stun_addr: Option<SocketAddr>,
    shutdown: watch::Sender<bool>,
    lan: Option<Arc<LanGate>>,
    tasks: Vec<JoinHandle<()>>,
}

impl RunningServer {
    /// Stops accepting, closes all sockets and waits for the tasks.
    pub async fn shutdown(self) {
        let _ = self.shutdown.send(true);
        if let Some(lan) = &self.lan {
            lan.close().await;
        }
        for t in self.tasks {
            let _ = t.await;
        }
    }
}

/// Blocking probe of `GET /healthz` on loopback, for `--healthcheck`.
pub fn healthcheck(port: u16) -> bool {
    use std::io::{Read, Write};
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut s) = std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(2)) else {
        return false;
    };
    let timeout = Some(Duration::from_secs(2));
    let _ = s.set_read_timeout(timeout);
    let _ = s.set_write_timeout(timeout);
    let req = "GET /healthz HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n";
    let mut raw = String::new();
    s.write_all(req.as_bytes()).is_ok()
        && s.read_to_string(&mut raw).is_ok()
        && raw.starts_with("HTTP/1.1 200")
        && raw.ends_with("ok\n")
}

/// The `--serve-web` directory as a static service, if one was given.
fn load_web(cli: &Cli) -> io::Result<Option<WebUi>> {
    match &cli.serve_web {
        Some(dir) if !dir.is_dir() => Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("--serve-web: {} is not a directory", dir.display()),
        )),
        Some(dir) => Ok(Some(static_service(dir, &csp::load_connect_origins(dir)?))),
        None => Ok(None),
    }
}

/// Binds the UDP socket of the STUN responder and starts serving it.
async fn spawn_stun(
    cli: &Cli,
    shutdown: watch::Receiver<bool>,
) -> io::Result<(SocketAddr, JoinHandle<()>)> {
    let socket = UdpSocket::bind(SocketAddr::new(cli.bind, cli.stun_port))
        .await
        .map_err(|e| {
            io::Error::new(
                e.kind(),
                format!("cannot bind the STUN port (use --no-stun to disable): {e}"),
            )
        })?;
    let addr = socket.local_addr()?;
    let task = tokio::spawn(stun::serve(
        Arc::new(socket),
        cli.stun_rate_per_min,
        shutdown,
    ));
    Ok((addr, task))
}

/// Runs the relay clock until shutdown.
fn spawn_ticker(hub: Arc<Hub>, mut stop: watch::Receiver<bool>) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(TICK);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                _ = interval.tick() => hub.tick(),
                _ = stop.changed() => return,
            }
        }
    })
}

pub async fn start(cfg: Config) -> io::Result<RunningServer> {
    let cli = &cfg.cli;
    let hub = Arc::new(
        Hub::new(cfg.relay_config(), cli.log_events, cfg.ice.issuer())
            .counting_pairings(cli.count_pairings),
    );
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let web = load_web(cli)?;
    let wiring = Wiring {
        cfg: &cfg,
        hub: hub.clone(),
        shutdown: shutdown_rx.clone(),
    };
    let bound = if cli.local {
        wiring.local(web).await?
    } else {
        wiring.public(web).await?
    };
    let Bound {
        signaling_addr,
        ui_addrs,
        mut tasks,
        lan,
    } = bound;

    let mut stun_addr = None;
    // Local mode never answers STUN: a laptop on a home network is no public STUN server.
    if !cli.no_stun && !cli.local {
        let (addr, task) = spawn_stun(cli, shutdown_rx.clone()).await?;
        stun_addr = Some(addr);
        tasks.push(task);
    }
    tasks.push(spawn_ticker(hub, shutdown_rx));

    Ok(RunningServer {
        signaling_addr,
        ui_addrs,
        stun_addr,
        shutdown: shutdown_tx,
        lan,
        tasks,
    })
}
