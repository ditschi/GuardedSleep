//! The host of a mailbox or ICE server URL.

/// `host` of a `ws://`/`wss://` mailbox URL or of a `stun:`/`turn:`/`turns:` URL (after the
/// scheme), without port, path or query; IPv6 literals lose their brackets.
pub(super) fn host_of(rest: &str) -> Option<&str> {
    let host = if let Some(v6) = rest.strip_prefix('[') {
        // Brackets only wrap an IPv6 literal.
        v6.split_once(']')
            .map(|(h, _)| h)
            .filter(|h| h.contains(':'))?
    } else {
        rest.split([':', '/', '?']).next()?
    };
    (!host.is_empty()).then_some(host)
}

/// The lower-case host of a relay mailbox URL, `None` for anything that is not `ws(s)://host...`.
pub(crate) fn mailbox_host(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("wss://")
        .or_else(|| url.strip_prefix("ws://"))?;
    host_of(rest).map(str::to_ascii_lowercase)
}
