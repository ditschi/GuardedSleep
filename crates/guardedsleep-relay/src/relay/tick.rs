//! Clock-driven work: handshake deadlines, TURN renewal, ping and stale-connection sweep.

use super::conns::Conn;
use super::effects::{CloseReason, RelayEffect};
use super::ids::{ConnId, Millis};
use super::turn::{Holder, TurnPolicy};
use super::{Admission, Entropy, Relay};

impl<E: Entropy> Relay<E> {
    pub fn on_tick(&mut self, now: Millis) -> Vec<RelayEffect> {
        let mut out = Vec::new();
        self.expire_unjoined(now, &mut out);
        self.renew_turn(now, &mut out);
        self.sweep_liveness(now, &mut out);
        out
    }

    /// How long a connection may stay unjoined, and what the close reason is when it does.
    fn join_deadline(&self) -> (Millis, CloseReason) {
        match self.cfg.admission {
            Admission::Required => (self.cfg.admission_timeout_ms, CloseReason::AdmissionTimeout),
            Admission::Open => (self.cfg.hello_timeout_ms, CloseReason::HelloTimeout),
        }
    }

    fn expire_unjoined(&mut self, now: Millis, out: &mut Vec<RelayEffect>) {
        let (deadline, reason) = self.join_deadline();
        let expired = self
            .conns
            .ids_where(|c| c.joined.is_none() && now.saturating_sub(c.connected_at) >= deadline);
        for conn in expired {
            self.drop_conn(conn, Some(reason), out);
        }
    }

    /// Pings every connection once per interval and drops those that missed the previous ping.
    fn sweep_liveness(&mut self, now: Millis, out: &mut Vec<RelayEffect>) {
        let last = *self.last_liveness.get_or_insert(now);
        if now.saturating_sub(last) < self.cfg.ping_interval_ms {
            return;
        }
        self.last_liveness = Some(now);
        for conn in self.conns.ids_where(|_| true) {
            self.ping_or_drop(conn, out);
        }
        self.limits.prune(now);
    }

    fn ping_or_drop(&mut self, conn: ConnId, out: &mut Vec<RelayEffect>) {
        let Some(c) = self.conns.get_mut(conn) else {
            return;
        };
        if c.awaiting_pong {
            self.drop_conn(conn, Some(CloseReason::Stale), out);
        } else {
            c.awaiting_pong = true;
            out.push(RelayEffect::Ping { conn });
        }
    }

    /// The TURN credential lifetime and cap, `None` when TURN is not configured.
    fn turn_policy(&self) -> Option<TurnPolicy> {
        self.cfg.turn_credential_ttl_ms.map(|ttl_ms| TurnPolicy {
            ttl_ms,
            max_live_per_addr: self.cfg.turn_max_live_per_addr,
        })
    }

    /// Half-lifetime renewal for every member whose room still holds both roles. A member whose
    /// room lost a role is not renewed; its old credential simply runs out.
    fn renew_turn(&mut self, now: Millis, out: &mut Vec<RelayEffect>) {
        if self.turn_policy().is_none() {
            return;
        }
        self.turn.expire(now);
        let due = self
            .conns
            .ids_where(|c: &Conn| c.renew_at.is_some_and(|t| t <= now));
        for conn in due {
            self.renew_member(conn, now, out);
        }
    }

    fn renew_member(&mut self, conn: ConnId, now: Millis, out: &mut Vec<RelayEffect>) {
        if self.sits_in_complete_room(conn) {
            self.issue_turn(conn, now, out);
        } else if let Some(c) = self.conns.get_mut(conn) {
            c.renew_at = None;
        }
    }

    fn sits_in_complete_room(&self, conn: ConnId) -> bool {
        self.conns
            .get(conn)
            .and_then(|c| c.joined.as_ref())
            .and_then(|j| self.rooms.get(&j.room))
            .is_some_and(|room| room.is_complete())
    }

    /// Emits `IssueIceServers` for `conn` unless the address already holds its cap of live
    /// credentials. The next attempt is due at half the lifetime either way, so a capped member
    /// is retried once older credentials of its address have expired; the room works without TURN
    /// meanwhile.
    pub(super) fn issue_turn(&mut self, conn: ConnId, now: Millis, out: &mut Vec<RelayEffect>) {
        let Some(policy) = self.turn_policy() else {
            return;
        };
        let Some(c) = self.conns.get_mut(conn) else {
            return;
        };
        c.renew_at = Some(now.saturating_add(policy.renew_after()));
        let holder = Holder { net: c.net, conn };
        if self.turn.grant(holder, now, policy) {
            out.push(RelayEffect::IssueIceServers { conn });
        }
    }
}
