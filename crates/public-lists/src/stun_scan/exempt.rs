//! Host names that are never a public STUN or TURN service.

/// Reserved or private names that are never a public STUN service. A name without a dot is a
/// placeholder or a LAN host name, not a public host.
pub fn exempt(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    let reserved = [
        "example",
        "invalid",
        "test",
        "localhost",
        "local",
        "internal",
    ];
    let documentation = ["example.com", "example.org", "example.net"];
    !h.contains('.')
        || h.rsplit('.')
            .next()
            .is_some_and(|tld| reserved.contains(&tld))
        || documentation
            .iter()
            .any(|d| h == *d || h.ends_with(&format!(".{d}")))
        || h.starts_with(|c: char| c.is_ascii_digit())
        || h.starts_with('[')
}
