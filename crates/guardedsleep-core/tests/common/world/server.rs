//! The fake signaling server: rooms of at most one baby and `parent_cap` parents, `hello`,
//! `members` and `signal` relaying, and the TCP-like loss of sockets.

use guardedsleep_core::link::LinkInput;
use guardedsleep_core::pairing::decode_psk;
use guardedsleep_core::protocol::Role;
use guardedsleep_core::testing::{decode_message, seal_key};
use serde_json::{Value, json};

use super::{Conn, World};

fn closed_input() -> LinkInput {
    LinkInput::MailboxClosed {
        id: 0,
        reason: "closed".into(),
    }
}

fn error_frame(code: &str) -> Value {
    json!({ "type": "error", "code": code, "message": "x" })
}

impl World {
    pub(super) fn has_conn(&self, sock: usize) -> bool {
        self.conns.get(sock).is_some_and(Option::is_some)
    }

    fn live_socks(&self) -> Vec<usize> {
        (0..self.conns.len())
            .filter(|s| self.conns[*s].is_some())
            .collect()
    }

    pub(super) fn open_signaling(&mut self, n: usize) {
        self.nodes[n].open_signaling_calls += 1;
        let s = self.conns.len();
        self.conns.push(None);
        self.nodes[n].sock = Some(s);
        if self.nodes[n].net_up {
            self.enqueue_sig(n, s, LinkInput::MailboxOpened { id: 0 });
        } else {
            self.delayed.push((self.now + 3_000, n, s, closed_input()));
        }
    }

    pub(super) fn close_signaling(&mut self, n: usize) {
        let Some(s) = self.nodes[n].sock.take() else {
            return;
        };
        if !self.has_conn(s) {
            return;
        }
        if self.nodes[n].net_up {
            self.remove_conn(s);
        } else {
            self.kill_timers.push((self.now + self.dead_after_ms, n, s));
        }
    }

    /// Delivers `msg` to the node behind `sock`; a partitioned node gets it when the net is back.
    pub(super) fn server_to_node(&mut self, sock: usize, msg: Value) {
        let Some(Some(conn)) = self.conns.get(sock) else {
            return;
        };
        let n = conn.node;
        if n >= self.nodes.len() {
            return;
        }
        if !self.nodes[n].net_up {
            self.held_to_node.push((n, sock, msg));
            return;
        }
        let bytes = msg.to_string();
        self.enqueue_sig(n, sock, LinkInput::MailboxFrame { id: 0, bytes });
    }

    pub(super) fn broadcast_members(&mut self) {
        let peers: Vec<Value> = self
            .conns
            .iter()
            .flatten()
            .map(|c| json!({ "clientId": c.client_id, "role": c.role.as_str() }))
            .collect();
        for s in self.live_socks() {
            self.server_to_node(s, json!({ "type": "members", "peers": peers }));
        }
    }

    pub(super) fn remove_conn(&mut self, sock: usize) {
        if self.has_conn(sock) {
            self.conns[sock] = None;
            self.broadcast_members();
        }
    }

    pub fn server_restart(&mut self) {
        for s in self.live_socks() {
            let n = self.conns[s].as_ref().map(|c| c.node);
            self.conns[s] = None;
            if let Some(n) = n.filter(|n| self.holds_socket(*n, s)) {
                self.enqueue_sig(n, s, closed_input());
            }
        }
        self.drain();
    }

    fn holds_socket(&self, n: usize, sock: usize) -> bool {
        self.nodes
            .get(n)
            .is_some_and(|node| node.sock == Some(sock) && node.net_up)
    }

    /// A stale baby socket the server has not noticed yet.
    pub fn add_ghost_baby(&mut self) -> usize {
        let s = self.conns.len();
        self.next_client += 1;
        self.conns.push(Some(Conn {
            node: usize::MAX,
            role: Role::Baby,
            client_id: format!("ghost{}", self.next_client),
        }));
        s
    }

    pub fn remove_ghost(&mut self, sock: usize) {
        self.remove_conn(sock);
    }

    pub fn client_id(&self, n: usize) -> Option<String> {
        let s = self.nodes[n].sock?;
        self.conns.get(s)?.as_ref().map(|c| c.client_id.clone())
    }

    pub(super) fn node_to_server(&mut self, n: usize, text: &str) {
        let Some(sock) = self.nodes[n].sock else {
            return;
        };
        if !self.nodes[n].net_up {
            self.held_to_server.push((n, text.to_owned()));
            return;
        }
        let server_has = self.has_conn(sock);
        let msg: Value = serde_json::from_str(text).expect("link sends valid JSON");
        let kind = msg["type"].as_str().unwrap_or("").to_owned();
        self.frames.push((n, text.to_owned()));
        match kind.as_str() {
            "hello" => self.hello(n, sock, &msg),
            // A reachability check pings a socket that never said hello; the server just answers.
            "ping" if !server_has => {}
            // TCP reset on the first send after the server dropped the socket.
            _ if !server_has => self.enqueue_sig(n, sock, closed_input()),
            "ping" => self.server_to_node(sock, json!({ "type": "pong" })),
            "signal" => self.relay_signal(n, sock, &msg),
            other => panic!("unexpected client message {other}"),
        }
    }

    fn relay_signal(&mut self, n: usize, sock: usize, msg: &Value) {
        let from = self.conns[sock]
            .as_ref()
            .expect("checked")
            .client_id
            .clone();
        let payload = msg["payload"].clone();
        self.server_signal_log.push((from.clone(), payload.clone()));
        let ty = self.record_sent(n, &payload);
        let rule = ty.as_deref().and_then(|t| {
            self.signal_faults
                .iter()
                .find(|f| f.from == n && f.message == t)
                .map(|f| f.delay_ms)
        });
        let to = msg["to"].as_str().unwrap_or("").to_owned();
        if let Some(i) = self.impostors.iter().position(|im| im.id == to) {
            self.impostors[i].inbox.push(payload);
            return;
        }
        let target = (0..self.conns.len()).find(|s| {
            self.conns[*s]
                .as_ref()
                .is_some_and(|c| c.client_id == to && *s != sock)
        });
        let Some(t) = target else { return };
        let frame = json!({ "type": "signal", "from": from, "payload": payload });
        match rule {
            // Lost on the way.
            Some(None) => {}
            // Late: delivered to the same socket after `ms`, unless its owner left it by then.
            Some(Some(ms)) => {
                let input = LinkInput::MailboxFrame {
                    id: 0,
                    bytes: frame.to_string(),
                };
                let to_node = self.conns[t].as_ref().map_or(n, |c| c.node);
                self.delayed.push((self.now + ms, to_node, t, input));
            }
            None => self.server_to_node(t, frame),
        }
    }

    /// What the test sees of a node's sealed signals: the decrypted message next to the payload.
    fn record_sent(&mut self, n: usize, payload: &Value) -> Option<String> {
        let psk = decode_psk(&self.nodes[n].cfg.psk_b64url).expect("psk");
        let message = seal_key(&psk).and_then(|k| decode_message(&k, payload))?;
        let ty = message["type"].as_str().map(str::to_owned);
        if let Some(t) = &ty {
            self.nodes[n].sent_signal_types.push(t.clone());
        }
        self.nodes[n].sent.push((message, payload.clone()));
        ty
    }

    fn members_of(&self, role: Role) -> usize {
        self.conns
            .iter()
            .flatten()
            .filter(|c| c.role == role)
            .count()
    }

    fn capacity_refusal(&self, role: Role) -> Option<&'static str> {
        match role {
            Role::Baby if self.members_of(Role::Baby) > 0 => Some("BABY_TAKEN"),
            Role::Parent if self.members_of(Role::Parent) >= self.parent_cap => Some("PARENT_CAP"),
            _ => None,
        }
    }

    /// The server answers with an error and drops the connection again.
    fn refuse(&mut self, sock: usize, conn: Conn, code: &str) {
        self.conns[sock] = Some(conn);
        self.server_to_node(sock, error_frame(code));
        self.conns[sock] = None;
    }

    fn hello(&mut self, n: usize, sock: usize, msg: &Value) {
        let role = if msg["role"] == "baby" {
            Role::Baby
        } else {
            Role::Parent
        };
        if msg["protocolVersion"] != 3 || self.reject_hello {
            let conn = Conn {
                node: n,
                role,
                client_id: String::new(),
            };
            self.refuse(sock, conn, "UNSUPPORTED_PROTOCOL");
            return;
        }
        let refusal = self.capacity_refusal(role);
        self.next_client += 1;
        let client_id = format!("c{}", self.next_client);
        let conn = Conn {
            node: n,
            role,
            client_id: client_id.clone(),
        };
        if let Some(code) = refusal {
            self.refuse(sock, conn, code);
            return;
        }
        self.conns[sock] = Some(conn);
        // The harness aliases rooms: it echoes the room id the client asked for, which is how an
        // outsider who only knows the room id (not the PSK) ends up next to a real peer.
        self.server_to_node(
            sock,
            json!({ "type": "welcome", "clientId": client_id, "roomId": msg["roomId"] }),
        );
        self.broadcast_members();
    }
}
