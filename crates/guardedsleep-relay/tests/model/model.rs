//! The independent model of rooms and admission the relay is checked against.

use std::collections::{HashMap, HashSet};

use guardedsleep_core::protocol::Role;
use guardedsleep_relay::{DeterministicEntropy, Relay, RelayEffect};
use serde_json::Value;

use crate::frames::ROOMS;

/// What a connection joined: room index, role and the client id the relay gave it.
type Seat = (usize, Role, String);

pub struct Model {
    required: bool,
    pub live: HashSet<u64>,
    pub pending: HashMap<u64, (Role, usize)>,
    pub joined: HashMap<u64, Seat>,
    pub nonce: HashMap<u64, String>,
    pub valid_answers: HashSet<u64>,
    last_members: HashMap<u64, Vec<String>>,
}

impl Model {
    pub fn new(required: bool) -> Self {
        Self {
            required,
            live: HashSet::new(),
            pending: HashMap::new(),
            joined: HashMap::new(),
            nonce: HashMap::new(),
            valid_answers: HashSet::new(),
            last_members: HashMap::new(),
        }
    }

    /// Records the effects of one relay call; a connection the relay closed is forgotten after
    /// the whole batch, because its last messages still count.
    pub fn observe(&mut self, effects: Vec<RelayEffect>) {
        let live_at_start = self.live.clone();
        let mut closed = Vec::new();
        for effect in effects {
            match effect {
                RelayEffect::Send { conn, text } => {
                    assert!(
                        live_at_start.contains(&conn.0),
                        "send to a connection the relay forgot"
                    );
                    self.observe_message(conn.0, &serde_json::from_str(&text).unwrap());
                }
                RelayEffect::Close { conn, .. } => closed.push(conn.0),
                RelayEffect::Ping { .. }
                | RelayEffect::Log { .. }
                | RelayEffect::IssueIceServers { .. } => {}
            }
        }
        for conn in closed {
            self.forget(conn);
        }
    }

    fn observe_message(&mut self, conn: u64, message: &Value) {
        if self.required {
            // The LAN names no room: no frame of a Required relay may carry the field.
            assert!(message.get("roomId").is_none(), "roomId on a LAN frame");
        }
        match message["type"].as_str().unwrap() {
            "challenge" => {
                self.nonce
                    .insert(conn, message["nonce"].as_str().unwrap().into());
            }
            "welcome" => self.observe_welcome(conn, message),
            "members" => {
                let ids = message["peers"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| p["clientId"].as_str().unwrap().to_owned())
                    .collect();
                self.last_members.insert(conn, ids);
            }
            _ => {}
        }
    }

    fn observe_welcome(&mut self, conn: u64, message: &Value) {
        let (role, room) = self.pending[&conn];
        if !self.required {
            assert_eq!(message["roomId"], ROOMS[room]);
        }
        if self.required {
            assert!(
                self.valid_answers.contains(&conn),
                "joined without a valid admission answer"
            );
        }
        let id = message["clientId"].as_str().unwrap().to_owned();
        self.joined.insert(conn, (room, role, id));
    }

    pub fn forget(&mut self, conn: u64) {
        self.live.remove(&conn);
        self.joined.remove(&conn);
        self.last_members.remove(&conn);
        self.nonce.remove(&conn);
        self.valid_answers.remove(&conn);
    }

    /// The joined members per room index.
    fn rooms(&self) -> HashMap<usize, Vec<(&Role, &String)>> {
        let mut rooms: HashMap<usize, Vec<(&Role, &String)>> = HashMap::new();
        for (room, role, id) in self.joined.values() {
            rooms.entry(*room).or_default().push((role, id));
        }
        rooms
    }

    /// Asserts the invariants of the relay against what this model saw.
    pub fn check(&self, relay: &Relay<DeterministicEntropy>) {
        let rooms = self.rooms();
        assert_room_caps(&rooms);
        assert_eq!(relay.conn_count(), self.live.len());
        assert_eq!(relay.room_count(), rooms.len());
        self.assert_member_lists(&rooms);
        self.assert_admitted_only_with_a_valid_answer();
    }

    /// Everybody in a room has been told the room's current members.
    fn assert_member_lists(&self, rooms: &HashMap<usize, Vec<(&Role, &String)>>) {
        for (conn, (room, _, _)) in &self.joined {
            let expect: HashSet<&String> = rooms[room].iter().map(|m| m.1).collect();
            let got: HashSet<&String> = self.last_members[conn].iter().collect();
            assert_eq!(got, expect, "stale member list for conn {conn}");
        }
    }

    fn assert_admitted_only_with_a_valid_answer(&self) {
        if !self.required {
            return;
        }
        for conn in self.joined.keys() {
            assert!(self.valid_answers.contains(conn) || !self.live.contains(conn));
        }
    }
}

fn assert_room_caps(rooms: &HashMap<usize, Vec<(&Role, &String)>>) {
    for (room, members) in rooms {
        let babies = members.iter().filter(|m| *m.0 == Role::Baby).count();
        let parents = members.len() - babies;
        assert!(babies <= 1, "room {room}: {babies} babies");
        assert!(parents <= 1, "room {room}: {parents} parents");
    }
}
