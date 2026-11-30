//! The host of a relay mailbox and the checks of ICE server URLs against it.

use super::server::IceServer;
use super::{MAX_ICE_FIELD_LEN, MAX_ICE_URLS, STUN_PORT};

/// The lower-case host of a relay mailbox's URL: the only host its ICE servers may name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RelayHost(String);

impl RelayHost {
    /// The host of a `ws://`/`wss://` mailbox URL, `None` for anything else.
    pub(crate) fn of_mailbox(url: &str) -> Option<Self> {
        let rest = url
            .strip_prefix("wss://")
            .or_else(|| url.strip_prefix("ws://"))?;
        host_of(rest).map(|h| Self(h.to_ascii_lowercase()))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    /// One to [`MAX_ICE_URLS`] URLs, all of this host.
    pub(super) fn owns_all(&self, urls: &[String]) -> bool {
        !urls.is_empty() && urls.len() <= MAX_ICE_URLS && urls.iter().all(|u| self.owns(u))
    }

    fn owns(&self, url: &str) -> bool {
        let Some(rest) = ["stun:", "turn:", "turns:"]
            .iter()
            .find_map(|scheme| url.strip_prefix(scheme))
        else {
            return false;
        };
        url.len() <= 256
            && url.chars().all(|c| c.is_ascii_graphic())
            && host_of(rest) == Some(self.0.as_str())
    }

    /// The built-in STUN of this host, for a relay that supplied no set.
    pub(super) fn fallback_stun(&self) -> IceServer {
        let host = &self.0;
        let url = if host.contains(':') {
            format!("stun:[{host}]:{STUN_PORT}")
        } else {
            format!("stun:{host}:{STUN_PORT}")
        };
        IceServer {
            urls: vec![url],
            username: None,
            credential: None,
        }
    }
}

/// `host` of a `ws://`/`wss://` mailbox URL or of a `stun:`/`turn:`/`turns:` URL (after the
/// scheme), without port, path or query; IPv6 literals lose their brackets.
fn host_of(rest: &str) -> Option<&str> {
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

/// A user name or credential: non-empty, bounded, printable ASCII.
pub(super) fn field_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= MAX_ICE_FIELD_LEN && s.chars().all(|c| c.is_ascii_graphic())
}
