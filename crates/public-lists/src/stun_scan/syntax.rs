//! The shape of a host in a `stun:` / `turn:` URL.

pub fn host_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'.' || b == b'-'
}

/// The text right after a `stun` / `turn` keyword on a line.
pub struct Tail<'a>(pub &'a str);

impl Tail<'_> {
    /// The host of a URL whose scheme name ended just before this tail: it starts with `:` or `s:`
    /// (`stun:` / `stuns:`, `turn:` / `turns:`), then an optional `//`, then host and port. Returns
    /// `None` when the tail is not the URL shape (the caller may then try other shapes). The host
    /// is not validated here; an IPv6 literal keeps its brackets.
    pub fn url_host(&self) -> Option<String> {
        let rest = self.0;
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
}
