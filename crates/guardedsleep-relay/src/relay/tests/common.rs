//! The driver all relay tests share: it feeds frames and ticks in and records every effect.
//!
//! Behaviour of the retired Node server (its tests: `git show ae71762d:apps/signaling-server`)
//! plus admission.

use std::collections::HashMap;

use guardedsleep_core::pairing::AdmissionChallenge;
pub(super) use guardedsleep_core::pairing::{AdmissionKey, admission_mac, derive_admission_key};
pub(super) use guardedsleep_core::protocol::Role;

pub(super) use super::super::*;

pub(super) const ROOM_V3: &str = "AAAAAAAAAAAAAAAAAAAAAA";
pub(super) const PSK: [u8; 32] = [9; 32];

/// Limits off, like the Node tests' `startServer`; tests override what they exercise.
pub(super) fn unlimited() -> RelayConfig {
    RelayConfig {
        hello_rate_per_min: 0,
        new_room_rate_per_min: 0,
        ..RelayConfig::default()
    }
}

/// The frame of an `admit` message: no room id, the relay finds the pairing from the key.
pub(super) fn admit_frame(role: Role, mac: &str) -> String {
    json!({"type":"admit","role":role.as_str(),"protocolVersion":3,"mac":mac}).to_string()
}

pub(super) const PING: &str = r#"{"type":"ping"}"#;

pub(super) struct H {
    pub(super) relay: Relay<DeterministicEntropy>,
    pub(super) inbox: HashMap<ConnId, Vec<Value>>,
    /// Every frame text the relay sent, as the platform would put it on the wire.
    pub(super) wire: Vec<String>,
    pub(super) closed: HashMap<ConnId, CloseReason>,
    pub(super) pings: HashMap<ConnId, usize>,
    pub(super) logs: Vec<LogEvent>,
    pub(super) now: Millis,
}

impl H {
    pub(super) fn new(cfg: RelayConfig) -> Self {
        Self {
            relay: Relay::new(cfg, DeterministicEntropy::new(7)),
            inbox: HashMap::new(),
            wire: Vec::new(),
            closed: HashMap::new(),
            pings: HashMap::new(),
            logs: Vec::new(),
            now: 0,
        }
    }

    pub(super) fn open() -> Self {
        Self::new(unlimited())
    }

    /// Pings every 100 ms, so a silent connection goes stale within a few ticks.
    pub(super) fn fast_ping() -> Self {
        Self::new(RelayConfig {
            ping_interval_ms: 100,
            ..unlimited()
        })
    }

    /// A relay that requires admission, with the key of [`PSK`] registered under the handle
    /// [`ROOM_V3`] (a registration label; it never appears in a frame).
    pub(super) fn required() -> Self {
        let mut h = Self::new(RelayConfig {
            admission: Admission::Required,
            ..unlimited()
        });
        h.relay
            .set_admission_key(ROOM_V3, derive_admission_key(&PSK))
            .unwrap();
        h
    }

    /// A relay that requires admission, with connection 1 holding its nonce.
    pub(super) fn challenged() -> Self {
        let mut h = Self::required();
        h.connect(ConnId(1));
        h
    }

    pub(super) fn apply(&mut self, effects: Vec<RelayEffect>) {
        for e in effects {
            match e {
                RelayEffect::Send { conn, text } => {
                    self.inbox
                        .entry(conn)
                        .or_default()
                        .push(serde_json::from_str(&text).unwrap());
                    self.wire.push(text);
                }
                RelayEffect::Ping { conn } => *self.pings.entry(conn).or_default() += 1,
                RelayEffect::Close { conn, reason } => {
                    self.closed.insert(conn, reason);
                }
                RelayEffect::Log { event } => self.logs.push(event),
                RelayEffect::IssueIceServers { .. } => {}
            }
        }
    }

    pub(super) fn connect_from(&mut self, id: ConnId, client: ClientKey) {
        let fx = self.relay.on_connect(id, client, self.now);
        self.apply(fx);
    }

    pub(super) fn connect(&mut self, id: ConnId) {
        self.connect_from(id, ClientKey(u128::from(id.0)));
    }

    pub(super) fn send(&mut self, id: ConnId, msg: &str) {
        let fx = self.relay.on_frame(id, msg.as_bytes(), self.now);
        self.apply(fx);
    }

    pub(super) fn hello(&mut self, id: ConnId, role: Role, room: &str, version: u32) {
        self.send(
            id,
            &json!({"type":"hello","role":role.as_str(),"roomId":room,"protocolVersion":version})
                .to_string(),
        );
    }

    /// Connects `id` and joins it with a v2 hello.
    pub(super) fn seat(&mut self, id: ConnId, role: Role, room: &str) {
        self.connect(id);
        self.hello(id, role, room, 2);
    }

    /// Like [`H::seat`], from the client address `client`.
    pub(super) fn seat_from(&mut self, id: ConnId, client: ClientKey, role: Role, room: &str) {
        self.connect_from(id, client);
        self.hello(id, role, room, 2);
    }

    /// `id` got an error `code` and was closed for `reason`.
    pub(super) fn assert_refused(&self, id: ConnId, code: &str, reason: CloseReason) {
        assert_eq!(self.first(id)["code"], code);
        assert_eq!(self.closed[&id], reason);
    }

    /// A baby (connection 1) and a parent (connection 2) in `room`.
    pub(super) fn pair(&mut self, room: &str) {
        self.seat(ConnId(1), Role::Baby, room);
        self.seat(ConnId(2), Role::Parent, room);
    }

    /// Answers the nonce of `id` with an `admit` that is keyed by `key`.
    pub(super) fn admit(&mut self, id: ConnId, role: Role, key: &AdmissionKey) {
        let mac = self.answer(id, role, key);
        self.send(id, &admit_frame(role, &mac));
    }

    /// Connects `id` and admits it with `key`.
    pub(super) fn admit_new(&mut self, id: ConnId, role: Role, key: &AdmissionKey) {
        self.connect(id);
        self.admit(id, role, key);
    }

    /// The admission answer of `id`'s nonce for `role` under `key`.
    pub(super) fn answer(&self, id: ConnId, role: Role, key: &AdmissionKey) -> String {
        let nonce = self.nonce_of(id);
        admission_mac(
            key,
            &AdmissionChallenge {
                nonce: &nonce,
                role,
            },
        )
        .unwrap()
    }

    pub(super) fn nonce_of(&self, id: ConnId) -> String {
        let c = self.first(id);
        assert_eq!(c["type"], "challenge");
        c["nonce"].as_str().unwrap().to_owned()
    }

    pub(super) fn tick(&mut self, ms: Millis) {
        self.now += ms;
        let fx = self.relay.on_tick(self.now);
        self.apply(fx);
    }

    pub(super) fn close(&mut self, id: ConnId) {
        let fx = self.relay.on_close(id);
        self.apply(fx);
    }

    pub(super) fn types(&self, id: ConnId) -> Vec<String> {
        self.inbox
            .get(&id)
            .map(|v| {
                v.iter()
                    .map(|m| m["type"].as_str().unwrap().to_owned())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(super) fn last(&self, id: ConnId) -> &Value {
        self.inbox.get(&id).and_then(|v| v.last()).unwrap()
    }

    pub(super) fn first(&self, id: ConnId) -> &Value {
        self.inbox.get(&id).and_then(|v| v.first()).unwrap()
    }

    /// The first message to `id` is the welcome, so the connection was admitted at once.
    pub(super) fn first_is_welcome(&self, id: ConnId) {
        assert_eq!(self.first(id)["type"], "welcome");
    }

    pub(super) fn joined(&self, id: ConnId) -> bool {
        self.types(id).iter().any(|t| t == "welcome")
    }

    pub(super) fn client_id(&self, id: ConnId) -> String {
        self.inbox[&id]
            .iter()
            .find(|m| m["type"] == "welcome")
            .unwrap()["clientId"]
            .as_str()
            .unwrap()
            .to_owned()
    }
}
