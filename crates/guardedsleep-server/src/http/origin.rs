//! Who may connect: the origin allowlist, the client address behind trusted proxies and the
//! Host/Origin guard of the loopback listener.

use std::net::IpAddr;

use axum::http::{HeaderMap, header};

/// Whether `X-Forwarded-For` is believed, and through how many proxies.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ProxyPolicy {
    pub(crate) trust_proxy: bool,
    pub(crate) trusted_hops: usize,
}

/// Empty allowlist allows everything. Native clients and tooling send no `Origin`; they pass even
/// when an allowlist is set (the same rule as the Node server).
pub fn origin_allowed(allowed: &[String], origin: Option<&str>) -> bool {
    if allowed.is_empty() {
        return true;
    }
    match origin.map(str::trim) {
        None | Some("") => true,
        Some(o) => allowed.iter().any(|a| a == o),
    }
}

/// The client address behind the trusted proxies: proxies append the address they saw to
/// `X-Forwarded-For`, so only the rightmost `trusted_hops` entries can be trusted.
pub(crate) fn client_ip(peer: IpAddr, forwarded_for: &str, policy: ProxyPolicy) -> IpAddr {
    if !policy.trust_proxy {
        return peer;
    }
    let entries: Vec<&str> = forwarded_for
        .split(',')
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .collect();
    entries
        .len()
        .checked_sub(policy.trusted_hops)
        .and_then(|i| entries.get(i))
        .and_then(|e| e.parse::<IpAddr>().ok())
        .unwrap_or(peer)
}

pub(super) fn forwarded_for(headers: &HeaderMap) -> String {
    headers
        .get_all(header::HeaderName::from_static("x-forwarded-for"))
        .iter()
        .filter_map(|v| v.to_str().ok())
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_PROXY: ProxyPolicy = ProxyPolicy {
        trust_proxy: true,
        trusted_hops: 1,
    };
    const TWO_PROXIES: ProxyPolicy = ProxyPolicy {
        trust_proxy: true,
        trusted_hops: 2,
    };
    const THREE_PROXIES: ProxyPolicy = ProxyPolicy {
        trust_proxy: true,
        trusted_hops: 3,
    };

    const UNTRUSTED: ProxyPolicy = ProxyPolicy {
        trust_proxy: false,
        trusted_hops: 1,
    };

    #[test]
    fn uses_the_rightmost_forwarded_hop_and_ignores_spoofed_leading_entries() {
        let peer = IpAddr::from([10, 0, 0, 9]);
        assert_eq!(
            client_ip(peer, "198.51.100.1, 203.0.113.1", ONE_PROXY),
            IpAddr::from([203, 0, 113, 1])
        );
        assert_eq!(
            client_ip(peer, "198.51.100.2, 203.0.113.1", ONE_PROXY),
            IpAddr::from([203, 0, 113, 1])
        );
        assert_eq!(
            client_ip(peer, "198.51.100.2, 203.0.113.2", ONE_PROXY),
            IpAddr::from([203, 0, 113, 2])
        );
    }

    #[test]
    fn uses_the_nth_hop_from_the_right() {
        let peer = IpAddr::from([10, 0, 0, 9]);
        let xff = "198.51.100.1, 203.0.113.1, 10.0.0.1";
        assert_eq!(
            client_ip(peer, xff, TWO_PROXIES),
            IpAddr::from([203, 0, 113, 1])
        );
        assert_eq!(
            client_ip(peer, xff, THREE_PROXIES),
            IpAddr::from([198, 51, 100, 1])
        );
    }

    #[test]
    fn falls_back_to_the_peer_without_trust_or_usable_entries() {
        let peer = IpAddr::from([10, 0, 0, 9]);
        assert_eq!(client_ip(peer, "203.0.113.1", UNTRUSTED), peer);
        assert_eq!(client_ip(peer, "", ONE_PROXY), peer);
        assert_eq!(client_ip(peer, "203.0.113.1", TWO_PROXIES), peer);
        assert_eq!(client_ip(peer, "not-an-ip", ONE_PROXY), peer);
    }

    #[test]
    fn allows_all_origins_when_the_allowlist_is_unset() {
        assert!(origin_allowed(&[], Some("https://evil.example")));
    }

    #[test]
    fn allows_an_empty_origin_when_the_allowlist_is_set() {
        let allowed = ["https://app.example".to_owned()];
        assert!(origin_allowed(&allowed, None));
        assert!(origin_allowed(&allowed, Some("")));
    }

    #[test]
    fn checks_the_origin_against_the_allowlist() {
        let allowed = [
            "https://good.example".to_owned(),
            "https://other.example".to_owned(),
        ];
        assert!(origin_allowed(&allowed, Some("https://good.example")));
        assert!(!origin_allowed(&allowed, Some("https://evil.example")));
    }
}
