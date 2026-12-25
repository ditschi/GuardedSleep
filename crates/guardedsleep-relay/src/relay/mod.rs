//! Rooms, admission, limits and liveness as a pure state machine.
//!
//! The pieces: [`config`] holds the limits, [`conns`] the sockets, [`rooms`] the members,
//! [`limits`] the rate limiters and [`turn`] the TURN credential ledger. `frame` parses and
//! dispatches inbound frames, `join` admits a client into a room, `signal` forwards sealed
//! envelopes and `tick` carries the clock-driven work (timeouts, TURN renewal, liveness).

use std::collections::HashMap;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use guardedsleep_core::pairing::AdmissionKey;
use guardedsleep_core::protocol::encode_challenge;
use serde_json::{Value, json};

mod config;
mod conns;
mod daily;
mod effects;
mod entropy;
mod frame;
mod ids;
mod join;
mod keys;
mod limits;
mod refusal;
mod rooms;
mod signal;
mod tick;
mod turn;

pub use config::{Admission, RelayConfig};
pub use daily::{DayTotal, UtcDay};
pub use effects::{CloseReason, LogEvent, RelayEffect};
pub use entropy::{DeterministicEntropy, Entropy};
pub use ids::{ClientKey, ConnId, Millis};
pub use keys::KeyTableFull;

use conns::{Conn, ConnTable, Origin};
use daily::DailyCount;
use effects::{log, push_close, send};
use ids::ClientId;
use keys::AdmissionKeys;
use limits::Limiters;
use rooms::Room;
use turn::TurnLedger;

#[derive(Debug)]
pub struct Relay<E: Entropy> {
    cfg: RelayConfig,
    entropy: E,
    conns: ConnTable,
    rooms: HashMap<String, Room>,
    keys: AdmissionKeys,
    limits: Limiters,
    turn: TurnLedger,
    daily: DailyCount,
    last_liveness: Option<Millis>,
}

impl<E: Entropy> Relay<E> {
    pub fn new(cfg: RelayConfig, entropy: E) -> Self {
        Self {
            limits: Limiters::new(&cfg),
            turn: TurnLedger::default(),
            daily: DailyCount::default(),
            cfg,
            entropy,
            conns: ConnTable::default(),
            rooms: HashMap::new(),
            keys: AdmissionKeys::default(),
            last_liveness: None,
        }
    }

    pub fn admission(&self) -> Admission {
        self.cfg.admission
    }

    pub fn room_count(&self) -> usize {
        self.rooms.len()
    }

    pub fn conn_count(&self) -> usize {
        self.conns.len()
    }

    /// Whether `conn` is in a room: on a Required relay only a verified admit gets it there, on an
    /// Open one the hello/join does. A frame that merely drew no close is not evidence of this.
    pub fn is_admitted(&self, conn: ConnId) -> bool {
        self.conns.get(conn).is_some_and(|c| c.joined.is_some())
    }

    /// Registers the admission key of one pairing (Required mode) under `handle`, a label for
    /// registering and removing it; it names the pairing's room inside the relay and never
    /// appears in a frame. Refused when the relay already holds `max_admission_keys` other keys;
    /// the key of a known handle is replaced.
    pub fn set_admission_key(
        &mut self,
        handle: &str,
        key: AdmissionKey,
    ) -> Result<(), KeyTableFull> {
        self.keys.set(handle, key, self.cfg.max_admission_keys)
    }

    /// `None` when no key is registered under `handle`, else whether it equals `key`.
    pub fn admission_key_matches(&self, handle: &str, key: &AdmissionKey) -> Option<bool> {
        self.keys.matches(handle, key)
    }

    /// Removes the key of `handle` and closes the sockets admitted under it: a forgotten pairing
    /// must not stay connected through a socket that was admitted before. Sockets of other
    /// handles are untouched. (In Required mode the room of an admitted socket is its handle.)
    #[must_use = "the platform has to apply the Close effects"]
    pub fn remove_admission_key(&mut self, handle: &str) -> Vec<RelayEffect> {
        self.keys.remove(handle);
        let mut out = Vec::new();
        let admitted = self
            .conns
            .ids_where(|c| c.joined.as_ref().is_some_and(|j| j.room == handle));
        for conn in admitted {
            self.drop_conn(conn, Some(CloseReason::Revoked), &mut out);
        }
        out
    }

    fn random_bytes<const N: usize>(&mut self) -> [u8; N] {
        let mut buf = [0u8; N];
        self.entropy.fill(&mut buf);
        buf
    }

    fn new_client_id(&mut self) -> ClientId {
        ClientId::from_random(self.random_bytes())
    }

    pub fn on_connect(&mut self, conn: ConnId, client: ClientKey, now: Millis) -> Vec<RelayEffect> {
        self.on_connect_in_net(conn, client, client, now)
    }

    /// Like [`Relay::on_connect`], with a separate `net` key that groups addresses for the TURN
    /// credential cap: the platform passes the IPv4 address, or the /64 prefix of an IPv6 address,
    /// so one household or one IPv6 customer shares one cap. Opaque and never logged.
    pub fn on_connect_in_net(
        &mut self,
        conn: ConnId,
        client: ClientKey,
        net: ClientKey,
        now: Millis,
    ) -> Vec<RelayEffect> {
        let mut out = Vec::new();
        if self.conns.contains(conn) {
            return out;
        }
        if self.is_full(client) {
            push_close(&mut out, conn, CloseReason::Capacity);
            return out;
        }
        let nonce = self.admission_nonce();
        if let Some(n) = &nonce {
            out.push(send(conn, encode_challenge(n)));
        }
        self.last_liveness.get_or_insert(now);
        let origin = Origin { client, net };
        self.conns.insert(conn, Conn::new(origin, nonce, now));
        out.push(log(LogEvent::Connected));
        out
    }

    /// Whether the relay or the client's address group has no connection slot left.
    fn is_full(&self, client: ClientKey) -> bool {
        self.conns.len() >= self.cfg.max_connections
            || self
                .conns
                .client_at_cap(client, self.cfg.max_connections_per_client)
    }

    /// The nonce a joiner must answer; only a relay that requires admission sends one.
    fn admission_nonce(&mut self) -> Option<String> {
        (self.cfg.admission == Admission::Required)
            .then(|| URL_SAFE_NO_PAD.encode(self.random_bytes::<16>()))
    }

    /// The socket is gone. Idempotent.
    pub fn on_close(&mut self, conn: ConnId) -> Vec<RelayEffect> {
        let mut out = Vec::new();
        self.drop_conn(conn, None, &mut out);
        out
    }

    pub fn on_pong(&mut self, conn: ConnId) {
        if let Some(c) = self.conns.get_mut(conn) {
            c.awaiting_pong = false;
        }
    }

    fn is_joined(&self, conn: ConnId) -> bool {
        self.conns.get(conn).is_some_and(|c| c.joined.is_some())
    }

    /// Answers the refusal; a closing one also drops the connection.
    fn refuse(&mut self, conn: ConnId, refusal: refusal::Refusal, out: &mut Vec<RelayEffect>) {
        match refusal {
            refusal::Refusal::Reply(error) => out.push(error.reply(conn)),
            refusal::Refusal::Close(rejection) => {
                out.push(rejection.error.reply(conn));
                self.drop_conn(conn, Some(rejection.reason), out);
            }
        }
    }

    fn broadcast_members(&self, room_id: &str, out: &mut Vec<RelayEffect>) {
        let Some(room) = self.rooms.get(room_id) else {
            return;
        };
        let peers: Vec<Value> = room
            .members
            .iter()
            .map(|m| json!({ "clientId": m.client_id.as_str(), "role": m.role.as_str() }))
            .collect();
        let text = json!({ "type": "members", "peers": peers }).to_string();
        for m in &room.members {
            out.push(send(m.conn, text.clone()));
        }
    }

    /// Forgets the connection; with a reason, also tells the platform to close it. The remaining
    /// members of its room get the new member list.
    fn drop_conn(&mut self, conn: ConnId, reason: Option<CloseReason>, out: &mut Vec<RelayEffect>) {
        let Some(c) = self.conns.remove(conn) else {
            return;
        };
        self.limits.forget(conn);
        // The credential stays live at the TURN server until it expires, so it keeps counting.
        self.turn.orphan(turn::Holder { net: c.net, conn });
        if let Some(reason) = reason {
            push_close(out, conn, reason);
        }
        if let Some(joined) = c.joined {
            self.leave_room(conn, &joined.room, out);
        }
    }

    fn leave_room(&mut self, conn: ConnId, room_id: &str, out: &mut Vec<RelayEffect>) {
        out.push(log(LogEvent::Left));
        let Some(room) = self.rooms.get_mut(room_id) else {
            return;
        };
        room.members.retain(|m| m.conn != conn);
        if room.members.is_empty() {
            self.rooms.remove(room_id);
        } else {
            self.broadcast_members(room_id, out);
        }
    }
}

#[cfg(test)]
mod tests;
