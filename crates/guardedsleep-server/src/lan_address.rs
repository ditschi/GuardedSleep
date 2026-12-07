//! The one private address of this machine that a PC baby shows in its invite (`GET /lan`,
//! `add-offline-lan` task 3.4).
//!
//! "One" is the interface the default route leaves through: connecting a UDP socket makes the
//! kernel pick that source address without sending a packet (std can do that), and `if-addrs`
//! (std cannot list interfaces) says which interface owns it, so that Docker, VPN, VM and
//! point-to-point adapters are refused by name and state. Only RFC 1918 (IPv4) and unique local
//! (IPv6) addresses qualify: never loopback, link-local, CGNAT (Tailscale) or a public address.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};

/// Name prefixes of virtual interfaces (Linux, macOS, Windows). Matched in lower case.
const VIRTUAL_PREFIXES: [&str; 18] = [
    "docker",
    "br-",
    "veth",
    "virbr",
    "vmnet",
    "vboxnet",
    "tun",
    "tap",
    "wg",
    "tailscale",
    "zt",
    "utun",
    "lxc",
    "cni",
    "flannel",
    "cali",
    "podman",
    "vethernet",
];

/// Substrings of virtual adapter names that Windows spells out ("VMware Network Adapter ...").
const VIRTUAL_PARTS: [&str; 6] = [
    "virtualbox",
    "vmware",
    "hyper-v",
    "vpn",
    "tailscale",
    "zerotier",
];

/// One interface address, as far as the choice needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Candidate {
    pub name: String,
    pub ip: IpAddr,
    pub up: bool,
    pub point_to_point: bool,
}

/// The one rule for "a LAN address": RFC 1918 (IPv4) and unique local `fc00::/7` (IPv6). An
/// IPv4-mapped IPv6 form is not one: each call site decides whether to unmap it first.
pub(crate) fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private(),
        IpAddr::V6(v6) => v6.segments()[0] & 0xfe00 == 0xfc00,
    }
}

fn is_virtual(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    VIRTUAL_PREFIXES.iter().any(|p| name.starts_with(p))
        || VIRTUAL_PARTS.iter().any(|p| name.contains(p))
}

/// The address to report: the default route's source, if a real private interface owns it.
pub(crate) fn pick(source: Option<IpAddr>, interfaces: &[Candidate]) -> Option<IpAddr> {
    let source = source.filter(|ip| is_private(*ip))?;
    interfaces
        .iter()
        .find(|c| c.ip == source)
        .filter(|c| c.up && !c.point_to_point && !is_virtual(&c.name))
        .map(|c| c.ip)
}

/// Validates a fixed address (the test seam) like a detected one, minus the interface checks.
pub(crate) fn accept(ip: IpAddr) -> Option<IpAddr> {
    is_private(ip).then_some(ip)
}

/// The source address the kernel would use towards the internet, without sending anything.
fn default_route_source() -> Option<IpAddr> {
    let probe = |bind: SocketAddr, target: SocketAddr| {
        let socket = UdpSocket::bind(bind).ok()?;
        socket.connect(target).ok()?;
        socket.local_addr().ok().map(|a| a.ip())
    };
    // Documentation addresses (RFC 5737, RFC 3849): routable by shape, owned by nobody.
    let v4 = probe(
        SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)),
        SocketAddr::from((Ipv4Addr::new(192, 0, 2, 1), 9)),
    );
    v4.or_else(|| {
        probe(
            SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0)),
            SocketAddr::from((Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1), 9)),
        )
    })
}

/// The private default-route address of this machine, or none.
pub(crate) fn detect() -> Option<IpAddr> {
    let interfaces: Vec<Candidate> = if_addrs::get_if_addrs()
        .ok()?
        .into_iter()
        .map(|i| Candidate {
            up: i.is_oper_up(),
            point_to_point: i.is_p2p(),
            ip: i.ip(),
            name: i.name,
        })
        .collect();
    pick(default_route_source(), &interfaces)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_one_lan_predicate_covers_every_address_class() {
        let yes = [
            "10.1.2.3",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.0.9",
            "fc00::1",
            "fd12:3456::9",
        ];
        // Mapped addresses are refused here; the peer guard unmaps them before asking.
        let no = [
            "127.0.0.1",
            "::1",
            "169.254.1.1",
            "fe80::1",
            "100.64.0.1",
            "172.32.0.1",
            "8.8.8.8",
            "2001:db8::1",
            "::ffff:192.168.1.5",
        ];
        for a in yes {
            assert!(is_private(a.parse().unwrap()), "{a}");
        }
        for a in no {
            assert!(!is_private(a.parse().unwrap()), "{a}");
        }
        assert!(is_private(
            "::ffff:192.168.1.5"
                .parse::<IpAddr>()
                .unwrap()
                .to_canonical()
        ));
    }

    fn nic(name: &str, ip: &str) -> Candidate {
        Candidate {
            name: name.to_owned(),
            ip: ip.parse().unwrap(),
            up: true,
            point_to_point: false,
        }
    }

    fn ip(s: &str) -> Option<IpAddr> {
        Some(s.parse().unwrap())
    }

    #[test]
    fn the_default_route_interface_wins_over_other_private_ones() {
        let nics = [nic("docker0", "172.17.0.1"), nic("eth0", "192.168.1.20")];
        assert_eq!(pick(ip("192.168.1.20"), &nics), ip("192.168.1.20"));
    }

    #[test]
    fn only_rfc1918_and_unique_local_addresses_qualify() {
        for good in [
            "10.1.2.3",
            "172.16.0.9",
            "172.31.255.1",
            "192.168.0.1",
            "fd00::1",
        ] {
            assert!(accept(good.parse().unwrap()).is_some(), "{good}");
        }
        for bad in [
            "8.8.8.8",
            "127.0.0.1",
            "169.254.1.1",
            "100.64.0.5",
            "172.32.0.1",
            "::1",
            "fe80::1",
            "2001:db8::1",
        ] {
            assert!(accept(bad.parse().unwrap()).is_none(), "{bad}");
        }
    }

    #[test]
    fn virtual_interfaces_are_refused_even_with_a_private_address() {
        for name in [
            "docker0",
            "br-1a2b3c",
            "veth12",
            "virbr0",
            "tun0",
            "wg0",
            "tailscale0",
            "utun3",
            "vEthernet (WSL)",
            "VMware Network Adapter VMnet8",
            "Ethernet 2 (VPN)",
        ] {
            let nics = [nic(name, "10.8.0.2")];
            assert_eq!(pick(ip("10.8.0.2"), &nics), None, "{name}");
        }
        for name in [
            "eth0", "enp3s0", "wlan0", "wlp2s0", "en0", "Ethernet", "Wi-Fi",
        ] {
            let nics = [nic(name, "10.8.0.2")];
            assert_eq!(pick(ip("10.8.0.2"), &nics), ip("10.8.0.2"), "{name}");
        }
    }

    #[test]
    fn a_down_or_point_to_point_interface_is_refused() {
        let mut down = nic("eth0", "192.168.1.20");
        down.up = false;
        assert_eq!(pick(ip("192.168.1.20"), &[down]), None);
        let mut p2p = nic("eth0", "192.168.1.20");
        p2p.point_to_point = true;
        assert_eq!(pick(ip("192.168.1.20"), &[p2p]), None);
    }

    #[test]
    fn no_route_or_an_unlisted_source_is_none() {
        let nics = [nic("eth0", "192.168.1.20")];
        assert_eq!(pick(None, &nics), None);
        assert_eq!(pick(ip("192.168.1.99"), &nics), None);
        assert_eq!(pick(ip("203.0.113.5"), &[nic("eth0", "203.0.113.5")]), None);
    }
}
