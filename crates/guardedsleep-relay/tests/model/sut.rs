//! The relay under test, driven by [`Op`]s and checked against the [`Model`].

use guardedsleep_core::pairing::{AdmissionChallenge, admission_mac, derive_admission_key};
use guardedsleep_core::protocol::Role;
use guardedsleep_relay::{
    Admission, ClientKey, ConnId, DeterministicEntropy, Millis, Relay, RelayConfig,
};

use crate::frames::{PSK, ROOMS, WRONG_PSK, admit_frame, hello_frame, role_of, signal_frame};
use crate::model::Model;
use crate::ops::Op;

pub struct Sut {
    pub relay: Relay<DeterministicEntropy>,
    pub model: Model,
    pub now: Millis,
}

impl Sut {
    pub fn new(required: bool) -> Self {
        let admission = if required {
            Admission::Required
        } else {
            Admission::Open
        };
        let mut relay = Relay::new(
            RelayConfig {
                admission,
                hello_rate_per_min: 0,
                new_room_rate_per_min: 0,
                ..RelayConfig::default()
            },
            DeterministicEntropy::new(42),
        );
        assert!(relay.set_admission_key(ROOMS[0], derive_admission_key(&PSK)));
        Self {
            relay,
            model: Model::new(required),
            now: 0,
        }
    }

    /// Sends one frame from `conn` and records what the relay answered.
    pub fn feed(&mut self, conn: u64, bytes: &[u8]) {
        let fx = self.relay.on_frame(ConnId(conn), bytes, self.now);
        self.model.observe(fx);
    }

    pub fn step(&mut self, op: &Op) {
        match *op {
            Op::Connect(c, k) => self.connect(u64::from(c), k),
            Op::Hello(c, baby, room) => self.hello(u64::from(c), baby, room),
            Op::Admit {
                conn,
                baby,
                room,
                good,
            } => self.admit(u64::from(conn), baby, room, good),
            Op::Signal(c, room) => self.feed(u64::from(c), signal_frame(room).as_bytes()),
            Op::Garbage(c) => self.feed(u64::from(c), b"\xff{{"),
            Op::Close(c) => self.close(u64::from(c)),
            Op::Pong(c) => self.relay.on_pong(ConnId(u64::from(c))),
            Op::Tick(ms) => self.tick(ms),
        }
        self.model.check(&self.relay);
    }

    fn connect(&mut self, conn: u64, client: u8) {
        if self.model.live.contains(&conn) {
            return;
        }
        self.model.live.insert(conn);
        self.model.pending.remove(&conn);
        let fx = self
            .relay
            .on_connect(ConnId(conn), ClientKey(u128::from(client)), self.now);
        self.model.observe(fx);
    }

    fn hello(&mut self, conn: u64, baby: bool, room: usize) {
        let role = role_of(baby);
        self.model.pending.insert(conn, (role, room));
        self.feed(conn, hello_frame(role, room).as_bytes());
    }

    fn admit(&mut self, conn: u64, baby: bool, room: usize, good: bool) {
        let role = role_of(baby);
        let mac = self.answer_mac(conn, role, room, good);
        self.expect_valid_answer(conn, room, good);
        self.model.pending.insert(conn, (role, room));
        self.feed(conn, admit_frame(role, room, &mac).as_bytes());
    }

    /// The answer to the connection's nonce, or a made-up one when it has none.
    fn answer_mac(&self, conn: u64, role: Role, room: usize, good: bool) -> String {
        let Some(nonce) = self.model.nonce.get(&conn) else {
            return "0".repeat(64);
        };
        let psk = if good { PSK } else { WRONG_PSK };
        let challenge = AdmissionChallenge {
            nonce,
            role,
            room_id: ROOMS[room],
        };
        admission_mac(&derive_admission_key(&psk), &challenge).unwrap()
    }

    /// Spends the connection's nonce; only the first, correct answer for the keyed room of a
    /// connection that has not joined may admit it.
    fn expect_valid_answer(&mut self, conn: u64, room: usize, good: bool) {
        if !self.model.live.contains(&conn) {
            return;
        }
        let first_answer = self.model.nonce.remove(&conn).is_some();
        let correct_first_answer = good && first_answer;
        if correct_first_answer && self.may_join_keyed_room(conn, room) {
            self.model.valid_answers.insert(conn);
        }
    }

    /// Only the first room has a key, and a connection that joined already cannot join again.
    fn may_join_keyed_room(&self, conn: u64, room: usize) -> bool {
        room == 0 && !self.model.joined.contains_key(&conn)
    }

    pub fn close(&mut self, conn: u64) {
        let was_live = self.model.live.contains(&conn);
        let fx = self.relay.on_close(ConnId(conn));
        if !was_live {
            assert!(fx.is_empty());
        }
        self.model.live.remove(&conn);
        self.model.joined.remove(&conn);
        self.model.observe(fx);
        self.model.forget(conn);
    }

    fn tick(&mut self, ms: u32) {
        self.now += Millis::from(ms);
        let fx = self.relay.on_tick(self.now);
        self.model.observe(fx);
    }
}
