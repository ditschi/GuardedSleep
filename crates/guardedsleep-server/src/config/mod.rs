//! Configuration from environment variables and command-line flags.
//!
//! The `SIGNALING_*` and `PORT` variables keep the names of the retired Node server, so existing
//! deployments keep working. A value that is missing, malformed (`5000ms` included) or out of range
//! falls back to the default. New options are flags with `GS_*` / `STUN_*` environment
//! counterparts. Docs: https://docs.rs/clap/latest/clap/_derive/index.html

use guardedsleep_relay::{Admission, RelayConfig};

use crate::discovery::Discovery;
use crate::lease::LeaseConfig;
use crate::turn::IceConfig;

mod cli;
mod env;
mod limits;

pub use cli::Cli;
pub(crate) use env::{Env, Setting, Var, csv_list};
pub use limits::Limits;

/// Where the PC baby's LAN address comes from.
#[derive(Debug, Clone, Copy, Default)]
pub enum LanAddressSource {
    /// The host's default route (production).
    #[default]
    Detect,
    /// Test seam: this address, validated like a detected one.
    Fixed(std::net::IpAddr),
    /// Test seam: the host has no suitable address.
    NoAddress,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub cli: Cli,
    pub limits: Limits,
    /// STUN and TURN settings; the default hands out neither.
    pub ice: IceConfig,
    /// Test seam: let loopback peers use the LAN port. Production never sets it, so the private
    /// range rule stays whole (tests connect from 127.0.0.1, the only address they have).
    pub lan_allow_loopback: bool,
    /// Where `GET /lan` takes its address from; only tests leave [`LanAddressSource::Detect`].
    pub lan_address: LanAddressSource,
    /// Test seam: the page token instead of a random one, so tests can send the cookie. `None` in
    /// production.
    pub page_token: Option<String>,
    /// Page lease timing of the loopback admission API; tests swap the clock.
    pub lease: LeaseConfig,
    /// mDNS for local mode (`add-offline-lan` task 3.6). `None` (the default): no discovery. The
    /// binary sets the real one; tests set a fake, so no test sends multicast.
    pub discovery: Option<std::sync::Arc<dyn Discovery>>,
}

impl Config {
    pub fn new(cli: Cli, limits: Limits) -> Result<Self, String> {
        validate(&cli, &limits)?;
        Ok(Self {
            cli,
            limits,
            ice: IceConfig::default(),
            lan_allow_loopback: false,
            lan_address: LanAddressSource::Detect,
            page_token: None,
            lease: LeaseConfig::default(),
            discovery: None,
        })
    }

    /// Test seam, see [`Config::lan_allow_loopback`].
    pub fn with_lan_loopback_peers(mut self) -> Self {
        self.lan_allow_loopback = true;
        self
    }

    /// Test seam, see [`Config::lan_address`].
    pub fn with_lan_address(mut self, address: Option<std::net::IpAddr>) -> Self {
        self.lan_address = address.map_or(LanAddressSource::NoAddress, LanAddressSource::Fixed);
        self
    }

    /// Test seam, see [`Config::page_token`].
    pub fn with_page_token(mut self, token: &str) -> Self {
        self.page_token = Some(token.to_owned());
        self
    }

    /// Test seam, see [`Config::lease`].
    pub fn with_lease(mut self, lease: LeaseConfig) -> Self {
        self.lease = lease;
        self
    }

    /// See [`Config::discovery`].
    pub fn with_discovery(mut self, discovery: std::sync::Arc<dyn Discovery>) -> Self {
        self.discovery = Some(discovery);
        self
    }

    pub fn with_ice(mut self, ice: IceConfig) -> Self {
        self.ice = ice;
        self
    }

    /// Local mode (phone or PC listener) requires admission; the public server does not.
    fn admission(&self) -> Admission {
        if self.cli.local {
            Admission::Required
        } else {
            Admission::Open
        }
    }

    pub fn relay_config(&self) -> RelayConfig {
        let l = &self.limits;
        RelayConfig {
            admission: self.admission(),
            max_parents_per_room: l.max_parents,
            hello_timeout_ms: l.hello_timeout_ms,
            ping_interval_ms: l.ping_interval_ms,
            hello_rate_per_min: l.hello_rate_per_min,
            new_room_rate_per_min: l.new_room_rate_per_min,
            max_connections_per_client: l.max_connections_per_ip,
            frame_rate_unjoined_per_min: l.frame_rate_unjoined_per_min,
            frame_rate_per_min: l.frame_rate_per_min,
            stun_urls: self.ice.stun_urls.clone(),
            turn_credential_ttl_ms: self.ice.turn_ttl_s().map(|s| u64::from(s) * 1000),
            turn_max_live_per_addr: self.ice.max_live_per_addr,
            ..RelayConfig::default()
        }
    }
}

/// Whether local mode was asked to use one fixed port for both listeners.
fn local_ports_collide(cli: &Cli) -> bool {
    let fixed_port = cli.local && cli.port != 0;
    fixed_port && cli.port == cli.ui_port
}

fn validate(cli: &Cli, limits: &Limits) -> Result<(), String> {
    if limits.production && limits.allowed_origins.is_empty() {
        return Err("SIGNALING_ALLOWED_ORIGINS must be set when NODE_ENV=production".into());
    }
    if local_ports_collide(cli) {
        return Err("--port and --ui-port must differ in local mode".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[test]
    fn production_requires_an_origin_allowlist() {
        let cli = Cli::parse_from(["guardedsleep-server"]);
        let prod = Limits::from_pairs(&[("NODE_ENV", "production")]);
        assert!(Config::new(cli.clone(), prod).is_err());
        let ok = Limits::from_pairs(&[
            ("NODE_ENV", "production"),
            ("SIGNALING_ALLOWED_ORIGINS", "https://a.example"),
        ]);
        assert!(Config::new(cli, ok).is_ok());
    }

    #[test]
    fn relay_limits_reach_the_relay_config() {
        let cfg = Config::new(
            Cli::parse_from(["x"]),
            Limits::from_pairs(&[
                ("SIGNALING_MAX_CONNECTIONS_PER_IP", "3"),
                ("SIGNALING_FRAME_RATE_PER_MIN", "50"),
            ]),
        )
        .unwrap();
        let r = cfg.relay_config();
        assert_eq!(r.max_connections_per_client, 3);
        assert_eq!(r.frame_rate_per_min, 50);
        assert_eq!(r.frame_rate_unjoined_per_min, 120);
    }

    #[test]
    fn local_mode_requires_admission() {
        let local =
            Config::new(Cli::parse_from(["x", "--local"]), Limits::from_pairs(&[])).unwrap();
        assert_eq!(local.relay_config().admission, Admission::Required);
        let public = Config::new(Cli::parse_from(["x"]), Limits::from_pairs(&[])).unwrap();
        assert_eq!(public.relay_config().admission, Admission::Open);
    }

    #[test]
    fn counting_pairings_is_off_unless_the_flag_asks_for_it() {
        let parsed = |args: &[&str]| Cli::try_parse_from(args).ok().map(|c| c.count_pairings);
        assert_eq!(parsed(&["x"]), Some(false));
        assert_eq!(parsed(&["x", "--count-pairings"]), Some(true));
    }

    #[test]
    fn local_mode_needs_two_different_ports() {
        let same = Cli::parse_from(["x", "--local", "--port", "9000", "--ui-port", "9000"]);
        assert!(Config::new(same, Limits::from_pairs(&[])).is_err());
        let ephemeral = Cli::parse_from(["x", "--local", "--port", "0", "--ui-port", "0"]);
        assert!(Config::new(ephemeral, Limits::from_pairs(&[])).is_ok());
        let public = Cli::parse_from(["x", "--port", "9000", "--ui-port", "9000"]);
        assert!(Config::new(public, Limits::from_pairs(&[])).is_ok());
    }
}
