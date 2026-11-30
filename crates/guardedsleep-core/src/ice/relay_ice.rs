//! What one relay mailbox supplied, as the core last accepted it.

use super::server::IceServer;
use super::validate::{field_ok, urls_ok};
use super::{ICE_EXPIRY_MARGIN_MS, MAX_ICE_TTL_S};
use crate::protocol::IceServersFrame;

/// A `ttl` of 1 to [`MAX_ICE_TTL_S`] seconds and well-formed credentials.
fn frame_ok(host: &str, f: &IceServersFrame) -> bool {
    let fields_ok = field_ok(&f.username) && field_ok(&f.credential);
    let ttl_ok = (1..=MAX_ICE_TTL_S).contains(&f.ttl);
    urls_ok(host, &f.urls) && fields_ok && ttl_ok
}

#[derive(Debug, Default)]
pub(crate) struct RelayIce {
    /// `welcome.iceServers`: replaced by every accepted `welcome`; no expiry (it has no credential).
    pub(super) stun: Option<IceServer>,
    /// The latest `ice_servers` set and the monotonic time (ms) after which it is not offered.
    pub(super) turn: Option<(IceServer, u64)>,
}

impl RelayIce {
    /// An accepted `welcome` of the relay at `host`. A missing or invalid field clears the set.
    pub fn on_welcome(&mut self, host: Option<&str>, urls: Option<Vec<String>>) {
        self.stun = match (host, urls) {
            (Some(h), Some(urls)) if urls_ok(h, &urls) => Some(IceServer {
                urls,
                username: None,
                credential: None,
            }),
            _ => None,
        };
    }

    /// An `ice_servers` frame received at `now` (monotonic ms). An invalid frame is dropped whole
    /// and leaves the previous set in place.
    pub fn on_ice_servers(&mut self, now: u64, host: Option<&str>, f: IceServersFrame) {
        let Some(host) = host else { return };
        if !frame_ok(host, &f) {
            return;
        }
        let end = now.saturating_add(f.ttl * 1000);
        // Expiry minus the margin; a TTL shorter than the margin is never offered.
        let Some(until) = end.checked_sub(ICE_EXPIRY_MARGIN_MS) else {
            return;
        };
        self.turn = Some((
            IceServer {
                urls: f.urls,
                username: Some(f.username),
                credential: Some(f.credential),
            },
            until,
        ));
    }
}
