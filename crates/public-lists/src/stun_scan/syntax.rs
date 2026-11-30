//! The shape of a host in a `stun:` / `turn:` URL.

pub fn host_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'.' || b == b'-'
}

/// The host of a URL whose scheme name ended just before `rest`: `rest` starts with `:` or `s:`
/// (`stun:` / `stuns:`, `turn:` / `turns:`), then an optional `//`, then host and port. Returns
/// `None` when `rest` is not the URL shape (the caller may then try other shapes). The host is
/// not validated here; an IPv6 literal keeps its brackets.
pub fn scheme_url_host(rest: &str) -> Option<String> {
    let after = rest.strip_prefix("s:").or_else(|| rest.strip_prefix(':'))?;
    let after = after.strip_prefix("//").unwrap_or(after);
    let host: String = after
        .bytes()
        .take_while(|b| host_byte(*b) || *b == b'[' || *b == b']' || *b == b':')
        .map(char::from)
        .collect();
    Some(if host.starts_with('[') {
        host
    } else {
        host.split(':').next().unwrap_or("").to_owned()
    })
}
