//! Host names the lint finds, and the hosts it lets through.

use std::collections::BTreeSet;

/// A host named in a text, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host(pub String);

impl Host {
    /// Reserved or private names that are never a public STUN service. A name without a dot is a
    /// placeholder or a LAN host name, not a public host.
    fn is_exempt(&self) -> bool {
        let h = self.0.to_ascii_lowercase();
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
}

/// The lower-case hosts that may be named: the `data/stun-servers.json` hosts and the project
/// server host.
pub struct Allowlist(BTreeSet<String>);

impl FromIterator<String> for Allowlist {
    fn from_iter<I: IntoIterator<Item = String>>(hosts: I) -> Self {
        Self(hosts.into_iter().collect())
    }
}

impl Allowlist {
    /// True for a listed host and for a reserved or private one (case-insensitive).
    pub fn permits(&self, host: &Host) -> bool {
        let lower = Host(host.0.to_ascii_lowercase());
        self.0.contains(&lower.0) || lower.is_exempt()
    }
}
