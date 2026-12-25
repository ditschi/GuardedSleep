#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::sync::Arc;

use clap::Parser;
use guardedsleep_server::RunningServer;
use guardedsleep_server::browser;
use guardedsleep_server::config::{Cli, Config, Limits};
use guardedsleep_server::discovery::MdnsDiscovery;
use guardedsleep_server::turn::IceConfig;

/// Prints `message` to stderr and exits with status 1.
fn fail(message: &str) -> ! {
    eprintln!("guardedsleep-server: {message}");
    std::process::exit(1);
}

fn load_config(cli: Cli) -> Result<Config, String> {
    let local = cli.local;
    let cfg = Config::new(cli, Limits::from_env())
        .and_then(|cfg| IceConfig::from_env().map(|ice| cfg.with_ice(ice)))?;
    // Only a local server advertises or browses; the public server never speaks mDNS.
    Ok(if local {
        cfg.with_discovery(Arc::new(MdnsDiscovery::new()))
    } else {
        cfg
    })
}

/// Never prints a URL, secret or credential.
fn announce_turn(cfg: &Config) {
    if cfg.ice.turn_enabled() {
        println!("turn credentials: enabled");
    } else {
        println!("turn credentials: off (set TURN_URLS and TURN_SECRET to enable)");
    }
}

fn announce_count(cfg: &Config) {
    if cfg.cli.count_pairings {
        println!("pairing count: on");
    }
}

fn announce_listeners(server: &RunningServer, local: bool) {
    if local {
        println!(
            "lan signaling port {} opens while a pairing is registered",
            server.signaling_addr.port()
        );
    } else {
        println!(
            "guardedsleep-server listening on port {}",
            server.signaling_addr.port()
        );
    }
    if let Some(stun) = server.stun_addr {
        println!("stun listening on udp port {}", stun.port());
    }
    for ui in &server.ui_addrs {
        println!("local ui on loopback port {}", ui.port());
    }
}

/// The URL is printed too, so a failed launch (no desktop session) still tells the user where to go.
fn open_browser(server: &RunningServer) {
    let Some(ui) = server.ui_addrs.first() else {
        return;
    };
    let url = browser::ui_url(ui.port());
    println!("open {url} in your browser");
    browser::open(&url);
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if cli.healthcheck {
        std::process::exit(if guardedsleep_server::healthcheck(cli.port) {
            0
        } else {
            1
        });
    }
    let cfg_local = cli.local;
    let cfg_opens_browser = cli.local && cli.serve_web.is_some() && !cli.no_open;
    let cfg = load_config(cli).unwrap_or_else(|e| fail(&e));
    announce_turn(&cfg);
    announce_count(&cfg);
    let server = guardedsleep_server::start(cfg)
        .await
        .unwrap_or_else(|e| fail(&e.to_string()));
    announce_listeners(&server, cfg_local);
    if cfg_opens_browser {
        open_browser(&server);
    }
    wait_for_stop().await;
    server.shutdown().await;
}

async fn wait_for_stop() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut term) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = term.recv() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}
