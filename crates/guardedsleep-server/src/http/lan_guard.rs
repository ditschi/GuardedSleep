//! The guard of the LAN signaling port in local mode: no browser pages, no public peers.
//!
//! A browser page always sends `Origin` on a WebSocket handshake, a native client never does, so
//! refusing every request with an `Origin` keeps web pages (including one on this machine's own
//! loopback UI) off the LAN port. The peer check keeps the port from serving anything but the
//! home network, even if the host is reachable from further away (port forward, IPv6 firewall
//! hole).

use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::Response;

use super::response::text;

/// What the LAN port accepts besides the private ranges.
#[derive(Debug, Clone, Copy)]
pub(super) struct LanPolicy {
    /// Test seam only: tests have no private address to connect from.
    pub(super) allow_loopback: bool,
}

/// RFC 1918 and ULA (`fc00::/7`) addresses, seen through an IPv4-mapped IPv6 form too (a dual
/// stack socket reports IPv4 peers that way). Link-local and loopback are not LAN peers.
fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => a.is_private(),
        IpAddr::V6(a) => match a.to_ipv4_mapped() {
            Some(v4) => v4.is_private(),
            None => a.octets().first().is_some_and(|b| b & 0xfe == 0xfc),
        },
    }
}

impl LanPolicy {
    fn peer_allowed(self, ip: IpAddr) -> bool {
        is_private(ip) || (self.allow_loopback && ip.to_canonical().is_loopback())
    }
}

pub(super) async fn guard(
    State(policy): State<LanPolicy>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    if req.headers().contains_key(header::ORIGIN) || !policy.peer_allowed(peer.ip()) {
        return text(StatusCode::FORBIDDEN, "forbidden\n");
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    const STRICT: LanPolicy = LanPolicy {
        allow_loopback: false,
    };

    #[test]
    fn only_rfc1918_and_ula_peers_pass() {
        for ok in [
            "10.0.0.1",
            "172.16.0.1",
            "172.31.255.254",
            "192.168.1.20",
            "fc00::1",
            "fd12:3456::9",
            "::ffff:192.168.1.20",
        ] {
            assert!(STRICT.peer_allowed(ip(ok)), "{ok}");
        }
        for bad in [
            "8.8.8.8",
            "172.32.0.1",
            "172.15.0.1",
            "192.169.0.1",
            "100.64.0.1",
            "169.254.1.1",
            "127.0.0.1",
            "::1",
            "fe80::1",
            "2001:db8::1",
            "fb00::1",
            "fe00::1",
            "::ffff:8.8.8.8",
            "::ffff:127.0.0.1",
        ] {
            assert!(!STRICT.peer_allowed(ip(bad)), "{bad}");
        }
    }

    #[test]
    fn the_seam_admits_loopback_and_nothing_else_new() {
        let seam = LanPolicy {
            allow_loopback: true,
        };
        assert!(seam.peer_allowed(ip("127.0.0.1")));
        assert!(seam.peer_allowed(ip("::1")));
        assert!(seam.peer_allowed(ip("::ffff:127.0.0.1")));
        assert!(!seam.peer_allowed(ip("8.8.8.8")));
        assert!(!seam.peer_allowed(ip("169.254.1.1")));
    }
}
