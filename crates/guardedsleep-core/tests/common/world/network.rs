//! Network partitions and process restarts of a node.

use guardedsleep_core::link::{Link, LinkInput};

use super::World;

impl World {
    pub fn set_net(&mut self, n: usize, up: bool) {
        let was = self.nodes[n].net_up;
        self.nodes[n].net_up = up;
        match (was, up) {
            (true, false) => self.net_went_down(n),
            (false, true) => self.net_came_back(n),
            _ => {}
        }
    }

    fn net_went_down(&mut self, n: usize) {
        self.nodes[n].down_since = Some(self.now);
        if let Some(s) = self.nodes[n].sock {
            self.kill_timers.push((self.now + self.dead_after_ms, n, s));
        }
    }

    /// The bytes held during the partition arrive now.
    fn net_came_back(&mut self, n: usize) {
        self.nodes[n].down_since = None;
        self.enqueue(n, LinkInput::NetworkAvailable);
        let (to_server, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.held_to_server)
            .into_iter()
            .partition(|(m, _)| *m == n);
        self.held_to_server = rest;
        for (_, text) in to_server {
            self.node_to_server(n, &text);
        }
        let (to_node, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.held_to_node)
            .into_iter()
            .partition(|(m, _, _)| *m == n);
        self.held_to_node = rest;
        for (_, sock, msg) in to_node {
            if self.has_conn(sock) {
                self.server_to_node(sock, msg);
            }
        }
        self.drain();
    }

    /// Process death and restart: sockets die, peers are not told, state is gone.
    pub fn restart(&mut self, n: usize, entropy: u64) {
        if let Some(s) = self.nodes[n].sock.take()
            && self.nodes[n].net_up
        {
            self.remove_conn(s);
        }
        let mut cfg = self.nodes[n].cfg.clone();
        cfg.paired_before = true;
        // A restart is a new run: a new seed, as the platforms draw one per run.
        self.nodes[n].restarts += 1;
        cfg.seed = vec![0x80 + (n as u8) * 16 + self.nodes[n].restarts as u8; 32];
        let node = &mut self.nodes[n];
        node.cfg = cfg.clone();
        node.link = Link::new(cfg).expect("valid config");
        node.pcs.clear();
        node.alive = true;
        self.start(n, entropy);
    }
}
