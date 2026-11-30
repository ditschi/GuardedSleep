//! Room members that hold the PSK but are no `Link`: the test scripts them.

use guardedsleep_core::envelope::MessageClass;
use guardedsleep_core::link::LinkInput;
use guardedsleep_core::protocol::Role;
use guardedsleep_core::testing::SealedPeer;
use serde_json::{Value, json};

use super::{Conn, Impostor, World};

impl World {
    /// Adds a PSK-holding room member that the test scripts.
    pub fn add_impostor(&mut self, id: &str, role: Role, psk: &[u8], seed: u8) -> usize {
        let sock = self.conns.len();
        self.conns.push(Some(Conn {
            node: usize::MAX,
            role,
            client_id: id.to_owned(),
        }));
        self.impostors.push(Impostor {
            id: id.to_owned(),
            peer: SealedPeer::new(role, psk, seed),
            sock,
            inbox: Vec::new(),
        });
        self.broadcast_members();
        self.drain();
        self.impostors.len() - 1
    }

    pub fn remove_impostor(&mut self, i: usize) {
        let sock = self.impostors[i].sock;
        self.remove_conn(sock);
        self.drain();
    }

    /// Sends the impostor's `here` to node `n` and settles the confirmation handshake.
    pub fn impostor_greets(&mut self, i: usize, n: usize) {
        let id = self.impostors[i].id.clone();
        let here = self.impostors[i].peer.here();
        self.inject_signal(n, &id, here);
        self.impostor_settle(i, n);
    }

    /// Answers everything node `n` sent to the impostor until both sides are quiet.
    pub fn impostor_settle(&mut self, i: usize, n: usize) {
        for _ in 0..10 {
            let inbox = std::mem::take(&mut self.impostors[i].inbox);
            if inbox.is_empty() {
                return;
            }
            let id = self.impostors[i].id.clone();
            for payload in inbox {
                let now = self.now;
                if let Ok((_, Some(reply))) = self.impostors[i].peer.accept(now, &payload) {
                    self.inject_signal(n, &id, reply);
                }
            }
        }
    }

    /// A message the impostor seals to node `n`'s confirmed session and delivers.
    pub fn impostor_says(&mut self, i: usize, n: usize, class: MessageClass, message: &Value) {
        let id = self.impostors[i].id.clone();
        let payload = self.impostors[i].peer.say(class, message);
        self.inject_signal(n, &id, payload);
    }

    /// Delivers a signaling `signal` message to `n` from an arbitrary client id.
    pub fn inject_signal(&mut self, n: usize, from: &str, payload: Value) {
        let text = json!({ "type": "signal", "from": from, "payload": payload }).to_string();
        self.input(n, LinkInput::MailboxFrame { id: 0, bytes: text });
    }
}
