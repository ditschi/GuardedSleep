//! The address rules of the mailbox entries: host names, ports and LAN addresses.

use std::net::{Ipv4Addr, Ipv6Addr};

/// An ASCII DNS label: letters, digits and inner hyphens, at most 63 characters.
fn is_dns_label(label: &str) -> bool {
    let inner_hyphens_only = !label.starts_with('-') && !label.ends_with('-');
    let allowed = label
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-');
    !label.is_empty() && label.len() <= 63 && inner_hyphens_only && allowed
}

/// An ASCII DNS name: dot-separated labels of letters, digits and inner hyphens. An IPv4 literal
/// passes as such a name; callers that must name a host, not an address, use [`is_relay_host`].
pub(crate) fn is_hostname(host: &str) -> bool {
    !host.is_empty() && host.len() <= 253 && host.split('.').all(is_dns_label)
}

/// The host of a relay entry: a DNS name, never an IP address. A relay is named, so its certificate
/// can be checked; an IPv4 literal (or any name whose last label is numeric, which no public
/// top-level domain is) is refused. IPv6 literals never pass `is_hostname`. A single-label name
/// (`nas`) and `localhost` or `*.localhost` name the local machine or network, never a public
/// relay, so they are refused too (an invite must not make a phone probe its own LAN over TLS).
fn is_relay_host(host: &str) -> bool {
    let local_name = !host.contains('.')
        || host
            .rsplit('.')
            .next()
            .is_some_and(|l| l.eq_ignore_ascii_case("localhost"));
    if local_name {
        return false;
    }
    let last_label_numeric = host
        .rsplit('.')
        .next()
        .is_some_and(|l| l.bytes().all(|b| b.is_ascii_digit()));
    is_hostname(host) && !last_label_numeric
}

/// A port as canonical decimal text: 1..=65535, no sign, no leading zero.
fn is_port(port: &str) -> bool {
    !port.starts_with('0')
        && port.len() <= 5
        && port.bytes().all(|b| b.is_ascii_digit())
        && port.parse::<u32>().is_ok_and(|p| (1..=65535).contains(&p))
}

/// `host[:port][/path]` with a conservative path alphabet (no query, fragment or whitespace).
pub(super) fn is_relay_address(rest: &str) -> bool {
    let (authority, path) = match rest.find('/') {
        Some(i) => rest.split_at(i),
        None => (rest, ""),
    };
    let host_ok = match authority.split_once(':') {
        Some((host, port)) => is_relay_host(host) && is_port(port),
        None => is_relay_host(authority),
    };
    host_ok
        && path.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'.' | b'_' | b'~' | b'%')
        })
}

/// The canonical `ip:port` (or `[ipv6]:port`) of an acceptable LAN address.
pub(super) fn lan_authority(rest: &str, allow_dev_loopback: bool) -> Option<String> {
    match rest.strip_prefix('[') {
        Some(inner) => ipv6_authority(inner, allow_dev_loopback),
        None => ipv4_authority(rest, allow_dev_loopback),
    }
}

/// `inner` is what follows the opening bracket: `<ipv6>]:<port>`.
fn ipv6_authority(inner: &str, allow_dev_loopback: bool) -> Option<String> {
    let (ip, port) = inner.split_once("]:")?;
    let ip: Ipv6Addr = ip.parse().ok()?;
    let unique_local = ip.segments().first().is_some_and(|s| s & 0xfe00 == 0xfc00);
    let ok = unique_local || (allow_dev_loopback && ip.is_loopback());
    (ok && is_port(port)).then(|| format!("[{ip}]:{port}"))
}

fn ipv4_authority(rest: &str, allow_dev_loopback: bool) -> Option<String> {
    let (ip, port) = rest.rsplit_once(':')?;
    if !is_port(port) {
        return None;
    }
    if allow_dev_loopback && ip == "localhost" {
        return Some(format!("localhost:{port}"));
    }
    let ip: Ipv4Addr = ip.parse().ok()?;
    let ok = ip.is_private() || (allow_dev_loopback && ip.is_loopback());
    ok.then(|| format!("{ip}:{port}"))
}
