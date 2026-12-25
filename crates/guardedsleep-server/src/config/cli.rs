//! The command-line flags and their `GS_*` / `STUN_*` environment counterparts.
//! Docs: https://docs.rs/clap/latest/clap/_derive/index.html

use std::net::IpAddr;
use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(name = "guardedsleep-server", version, about)]
pub struct Cli {
    /// Port of the signaling WebSocket and HTTP endpoint (TCP).
    #[arg(long, env = "PORT", default_value_t = 8787)]
    pub port: u16,

    /// Address to bind the signaling (and in public mode the HTTP) listener and STUN to.
    #[arg(long, env = "GS_BIND", default_value = "0.0.0.0")]
    pub bind: IpAddr,

    /// Local mode (ADR-021): the UI and registration endpoint bind to loopback only, `Origin` and
    /// `Host` are checked there, only the signaling port binds to `--bind`, and the relay requires
    /// admission (keys are registered over loopback with `PUT /admission/<handle>`).
    #[arg(long, env = "GS_LOCAL", value_parser = clap::builder::BoolishValueParser::new())]
    pub local: bool,

    /// Port of the loopback UI listener in local mode.
    #[arg(long, env = "GS_UI_PORT", default_value_t = 8080)]
    pub ui_port: u16,

    /// Serve the static web UI from this directory (SPA fallback to `index.html`).
    #[arg(long, env = "GS_SERVE_WEB", value_name = "DIR")]
    pub serve_web: Option<PathBuf>,

    /// Do not open the default browser on the local UI at start (local mode with `--serve-web`).
    #[arg(long, env = "GS_NO_OPEN", value_parser = clap::builder::BoolishValueParser::new())]
    pub no_open: bool,

    /// UDP port of the built-in STUN Binding responder.
    #[arg(long, env = "STUN_PORT", default_value_t = 3478)]
    pub stun_port: u16,

    /// Do not start the STUN responder.
    #[arg(long, env = "STUN_DISABLED", value_parser = clap::builder::BoolishValueParser::new())]
    pub no_stun: bool,

    /// Binding requests answered per client address and minute (with the 44-byte and 2.2x response
    /// bound this keeps the responder useless as a traffic amplifier).
    #[arg(long, env = "STUN_RATE_PER_MIN", default_value_t = 60)]
    pub stun_rate_per_min: u32,

    /// Probe `GET /healthz` on 127.0.0.1:<port> and exit 0 when healthy, 1 otherwise. For the
    /// container HEALTHCHECK: the distroless image has no shell or curl.
    #[arg(long)]
    pub healthcheck: bool,

    /// Print relay events (connect, join, leave, close reason; never addresses or ids) to stderr.
    #[arg(long, env = "GS_LOG_EVENTS", value_parser = clap::builder::BoolishValueParser::new())]
    pub log_events: bool,

    /// Count the pairings active per UTC day and log one number at midnight (no id, no address).
    /// Off by default.
    #[arg(long, env = "GS_COUNT_PAIRINGS", value_parser = clap::builder::BoolishValueParser::new())]
    pub count_pairings: bool,
}
