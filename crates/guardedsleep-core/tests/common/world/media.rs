//! The fake WebRTC stack: SDP, peer connections that connect when both ends hold both
//! descriptions, DTLS fingerprint reports, DataChannel delivery and failures after a partition.

use guardedsleep_core::link::LinkInput;
use guardedsleep_core::protocol::Role;
use serde_json::{Value, json};

use super::{Dtls, Pc, ProofFault, World};
use crate::common::colon_fingerprint;

/// The same MAC with its first hex digit flipped.
fn corrupt_mac(text: &str) -> String {
    let mut v: Value = serde_json::from_str(text).expect("json");
    let mac = v["mac"].as_str().unwrap_or("").to_owned();
    let flipped = if mac.starts_with('0') { "1" } else { "0" };
    v["mac"] = json!(format!("{flipped}{}", &mac[1..]));
    v.to_string()
}

impl World {
    fn sdp(&self, n: usize, fp: &str) -> String {
        // The monitoring line first, the talk line second (`link-supervision`, "Sans-IO interface
        // contract"). `baby_direction` is the baby's monitoring direction, so a test can break it.
        let (monitor, talk) = match self.nodes[n].role {
            Role::Baby => (self.nodes[n].baby_direction, "recvonly"),
            Role::Parent => ("recvonly", self.nodes[n].parent_talk_direction),
        };
        let pad = match self.nodes[n].sdp_pad {
            0 => String::new(),
            k => format!("a=x-pad:{}\r\n", "x".repeat(k)),
        };
        let opus = if self.nodes[n].opus_sdp {
            "a=rtpmap:111 opus/48000/2\r\na=fmtp:111 minptime=10;useinbandfec=1\r\n"
        } else {
            ""
        };
        format!(
            "v=0\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na={monitor}\r\n{opus}m=audio 9 UDP/TLS/RTP/SAVPF 111\r\na={talk}\r\n{opus}{pad}a=fingerprint:sha-256 {}\r\n",
            colon_fingerprint(fp)
        )
    }

    pub(super) fn local_description(&mut self, n: usize, attempt: u32, sdp_type: &str) {
        let Some(pc) = self.nodes[n].pcs.get_mut(&attempt) else {
            return;
        };
        pc.local = true;
        let fp = pc.fp.clone();
        let sdp = self.sdp(n, &fp);
        self.enqueue(
            n,
            LinkInput::AttemptLocalDescription {
                attempt,
                sdp_type: sdp_type.into(),
                sdp,
            },
        );
    }

    pub(super) fn set_remote(&mut self, n: usize, attempt: u32, sdp: &str) {
        self.nodes[n].remote_sdps.push(sdp.to_owned());
        let fp: String = sdp
            .lines()
            .find_map(|l| l.strip_prefix("a=fingerprint:sha-256 "))
            .map(|v| v.replace(':', "").to_lowercase())
            .unwrap_or_default();
        let peer = self.attempt_with_fp(n, &fp);
        if let Some(pc) = self.nodes[n].pcs.get_mut(&attempt) {
            pc.remote = true;
            pc.peer = peer;
        }
    }

    /// The attempt of any other node whose certificate has this fingerprint.
    fn attempt_with_fp(&self, n: usize, fp: &str) -> Option<(usize, u32)> {
        let others = self.nodes.iter().enumerate().filter(|(m, _)| *m != n);
        others
            .flat_map(|(m, node)| {
                node.pcs
                    .iter()
                    .filter(|(_, pc)| pc.fp == fp)
                    .map(move |(h, _)| (m, *h))
            })
            .last()
    }

    // ---- connecting and failing ------------------------------------------------------------

    pub(super) fn connect_all(&mut self) {
        if self.block_media {
            return;
        }
        for (n, h, m, hp) in self.ready_pairs() {
            self.connect_end(n, h, (m, hp));
            self.connect_end(m, hp, (n, h));
        }
    }

    /// Attempts whose both ends are negotiated and whose nodes are reachable; the lower node
    /// number reports each pair once.
    fn ready_pairs(&self) -> Vec<(usize, u32, usize, u32)> {
        let mut ready = Vec::new();
        for (n, node) in self.nodes.iter().enumerate() {
            for (h, pc) in &node.pcs {
                let Some((m, hp)) = pc.peer else { continue };
                if n < m && self.can_connect(n, pc, m, hp) {
                    ready.push((n, *h, m, hp));
                }
            }
        }
        ready
    }

    fn can_connect(&self, n: usize, pc: &Pc, m: usize, hp: u32) -> bool {
        let Some(other) = self.nodes[m].pcs.get(&hp) else {
            return false;
        };
        let negotiated = pc.negotiated() && other.negotiated();
        negotiated && !pc.connected && self.both_up(n, m)
    }

    pub(super) fn both_up(&self, n: usize, m: usize) -> bool {
        self.nodes[n].net_up && self.nodes[m].net_up
    }

    fn connect_end(&mut self, x: usize, hx: u32, remote: (usize, u32)) {
        self.nodes[x].pcs.get_mut(&hx).expect("pc").connected = true;
        let real = colon_fingerprint(&self.nodes[remote.0].pcs[&remote.1].fp);
        self.pc_state(x, hx, "connected");
        self.enqueue(x, LinkInput::AttemptDataOpen { attempt: hx });
        if let Some(fingerprint) = self.reported_fingerprint(x, real) {
            self.enqueue(
                x,
                LinkInput::AttemptDtlsFingerprint {
                    attempt: hx,
                    fingerprint,
                },
            );
        }
    }

    fn reported_fingerprint(&self, x: usize, real: String) -> Option<String> {
        match self.nodes[x].dtls {
            Dtls::Honest => Some(real),
            Dtls::Mismatch => Some(colon_fingerprint(&"ee".repeat(32))),
            Dtls::Silent => None,
        }
    }

    fn pc_state(&mut self, n: usize, attempt: u32, state: &str) {
        self.enqueue(
            n,
            LinkInput::AttemptPcState {
                attempt,
                state: state.into(),
            },
        );
    }

    pub(super) fn pc_failures(&mut self) {
        for n in 0..self.nodes.len() {
            if !self.partitioned_too_long(n) {
                continue;
            }
            let handles: Vec<u32> = self.nodes[n]
                .pcs
                .iter()
                .filter(|(_, p)| p.connected && p.alive())
                .map(|(h, _)| *h)
                .collect();
            for h in handles {
                self.fail_pc(n, h);
            }
        }
    }

    fn partitioned_too_long(&self, n: usize) -> bool {
        self.nodes[n]
            .down_since
            .is_some_and(|since| self.now.saturating_sub(since) >= self.pc_fail_after_ms)
    }

    /// The attempt fails on `n`; its peer, if still alive, sees it fail as well.
    fn fail_pc(&mut self, n: usize, h: u32) {
        let peer = self.nodes[n].pcs[&h].peer;
        self.nodes[n].pcs.get_mut(&h).expect("pc").failed = true;
        self.pc_state(n, h, "failed");
        let Some((m, hp)) = peer else { return };
        let Some(p) = self.nodes[m].pcs.get_mut(&hp) else {
            return;
        };
        if !p.alive() {
            return;
        }
        p.failed = true;
        self.pc_state(m, hp, "failed");
    }

    pub(super) fn close_attempt(&mut self, n: usize, attempt: u32) {
        let Some(pc) = self.nodes[n].pcs.get_mut(&attempt) else {
            return;
        };
        pc.closed = true;
        let (connected, peer) = (pc.connected, pc.peer);
        let Some((m, hp)) = peer else { return };
        let open = self.nodes[m].pcs.get(&hp).is_some_and(|p| !p.closed);
        let peer_reachable = open && self.both_up(n, m);
        if connected && peer_reachable {
            self.enqueue(m, LinkInput::AttemptDataClosed { attempt: hp });
        }
    }

    // ---- DataChannel -----------------------------------------------------------------------

    /// The peer end of the DataChannel of `attempt` on `n`, if both ends can carry data now.
    fn data_route(&self, n: usize, attempt: u32) -> Option<(usize, u32)> {
        let pc = self.nodes[n].pcs.get(&attempt)?;
        let (m, hp) = pc.peer?;
        let other = self.nodes[m].pcs.get(&hp)?;
        let reachable = self.both_up(n, m);
        let carries = pc.carries_data() && other.carries_data();
        (reachable && carries).then_some((m, hp))
    }

    pub(super) fn send_data(&mut self, n: usize, attempt: u32, text: &str) {
        let Some((m, hp)) = self.data_route(n, attempt) else {
            return;
        };
        let text = match self.nodes[n].data_fault(text) {
            ProofFault::None => text.to_owned(),
            ProofFault::Withhold => return,
            ProofFault::Corrupt => corrupt_mac(text),
        };
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            self.nodes[n].data_sent.push((self.now, v));
        }
        self.enqueue(m, LinkInput::AttemptDataMessage { attempt: hp, text });
    }

    /// Delivers a DataChannel text to the live attempt of `n`, as if the peer had sent it.
    pub fn inject_data(&mut self, n: usize, text: &str) {
        let h = self.nodes[n]
            .pcs
            .iter()
            .find(|(_, p)| !p.closed)
            .map(|(h, _)| *h)
            .expect("live attempt");
        self.input(
            n,
            LinkInput::AttemptDataMessage {
                attempt: h,
                text: text.to_owned(),
            },
        );
    }

    /// The SDP fingerprint (plain hex) of the live attempt of `n`; `None` without one.
    pub fn live_fp(&self, n: usize) -> Option<String> {
        self.nodes[n]
            .pcs
            .values()
            .find(|p| !p.closed)
            .map(|p| p.fp.clone())
    }
}
