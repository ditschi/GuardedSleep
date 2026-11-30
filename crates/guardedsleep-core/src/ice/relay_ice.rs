//! What one relay mailbox supplied, as the core last accepted it, and what it contributes to an
//! attempt at a given time.

use super::host::{RelayHost, field_ok};
use super::server::IceServer;
use super::{ICE_EXPIRY_MARGIN_MS, MAX_ICE_TTL_S};
use crate::protocol::IceServersFrame;
use crate::time::{DurationMs, MonoMs};

const ICE_EXPIRY_MARGIN: DurationMs = DurationMs::new(ICE_EXPIRY_MARGIN_MS);

/// A `ttl` of 1 to [`MAX_ICE_TTL_S`] seconds and well-formed credentials.
fn frame_ok(host: &RelayHost, f: &IceServersFrame) -> bool {
    let fields_ok = field_ok(&f.username) && field_ok(&f.credential);
    let ttl_ok = (1..=MAX_ICE_TTL_S).contains(&f.ttl);
    host.owns_all(&f.urls) && fields_ok && ttl_ok
}

#[derive(Debug, Default)]
pub(crate) struct RelayIce {
    /// `welcome.iceServers`: replaced by every accepted `welcome`; no expiry (it has no credential).
    pub(super) stun: Option<IceServer>,
    /// The latest `ice_servers` set and the monotonic time after which it is not offered.
    pub(super) turn: Option<(IceServer, MonoMs)>,
}

impl RelayIce {
    /// An accepted `welcome` of the relay at `host`. A missing or invalid field clears the set.
    pub(crate) fn on_welcome(&mut self, host: Option<&RelayHost>, urls: Option<Vec<String>>) {
        self.stun = match (host, urls) {
            (Some(h), Some(urls)) if h.owns_all(&urls) => Some(IceServer {
                urls,
                username: None,
                credential: None,
            }),
            _ => None,
        };
    }

    /// An `ice_servers` frame received at `now`. An invalid frame is dropped whole and leaves the
    /// previous set in place.
    pub(crate) fn on_ice_servers(
        &mut self,
        now: MonoMs,
        host: Option<&RelayHost>,
        f: IceServersFrame,
    ) {
        let Some(host) = host else { return };
        if !frame_ok(host, &f) {
            return;
        }
        let end = now.after(DurationMs::from_secs(f.ttl));
        // Expiry minus the margin; a TTL shorter than the margin is never offered.
        let Some(until) = end.checked_before(ICE_EXPIRY_MARGIN) else {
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

    /// Appends the still-valid sets at `now` (STUN, then TURN); an expired TURN set is dropped.
    pub(super) fn valid_sets(&mut self, now: MonoMs, out: &mut Vec<IceServer>) {
        if self.turn.as_ref().is_some_and(|(_, until)| now > *until) {
            self.turn = None;
        }
        out.extend(self.stun.iter().cloned());
        out.extend(self.turn.iter().map(|(s, _)| s.clone()));
    }

    /// Appends this relay's contribution at `now`: its still-valid sets, or the STUN fallback
    /// when it has none. Expired sets are dropped.
    pub(crate) fn collect(&mut self, now: MonoMs, host: &RelayHost, out: &mut Vec<IceServer>) {
        let before = out.len();
        self.valid_sets(now, out);
        if out.len() == before {
            out.push(host.fallback_stun());
        }
    }
}
