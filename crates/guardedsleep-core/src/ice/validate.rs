//! The checks of an ICE server set against the host of the relay that sent it.

use super::host::host_of;
use super::{MAX_ICE_FIELD_LEN, MAX_ICE_URLS};

fn url_ok(host: &str, url: &str) -> bool {
    let Some(rest) = ["stun:", "turn:", "turns:"]
        .iter()
        .find_map(|scheme| url.strip_prefix(scheme))
    else {
        return false;
    };
    url.len() <= 256 && url.chars().all(|c| c.is_ascii_graphic()) && host_of(rest) == Some(host)
}

/// One to [`MAX_ICE_URLS`] URLs, all of the relay's own host.
pub(super) fn urls_ok(host: &str, urls: &[String]) -> bool {
    !urls.is_empty() && urls.len() <= MAX_ICE_URLS && urls.iter().all(|u| url_ok(host, u))
}

/// A user name or credential: non-empty, bounded, printable ASCII.
pub(super) fn field_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= MAX_ICE_FIELD_LEN && s.chars().all(|c| c.is_ascii_graphic())
}
