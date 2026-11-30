//! What a relay contributes to an attempt at a given time: its valid sets, or the built-in STUN.

use super::STUN_PORT;
use super::relay_ice::RelayIce;
use super::server::IceServer;

/// The built-in STUN of a relay host, for a relay that supplied no set.
fn fallback_stun(host: &str) -> IceServer {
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

impl RelayIce {
    /// Appends the still-valid sets at `now` (STUN, then TURN); an expired TURN set is dropped.
    pub(super) fn valid_sets(&mut self, now: u64, out: &mut Vec<IceServer>) {
        if self.turn.as_ref().is_some_and(|(_, until)| now > *until) {
            self.turn = None;
        }
        out.extend(self.stun.iter().cloned());
        out.extend(self.turn.iter().map(|(s, _)| s.clone()));
    }

    /// Appends this relay's contribution at `now`: its still-valid sets, or the STUN fallback
    /// when it has none. Expired sets are dropped.
    pub fn collect(&mut self, now: u64, host: &str, out: &mut Vec<IceServer>) {
        let before = out.len();
        self.valid_sets(now, out);
        if out.len() == before {
            out.push(fallback_stun(host));
        }
    }
}
