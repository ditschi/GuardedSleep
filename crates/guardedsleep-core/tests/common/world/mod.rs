//! In-memory world for driving two or more `Link`s against a fake signaling server and a fake
//! WebRTC stack, with controllable network partitions, process restarts and time jumps.
//!
//! The state lives here; the behaviour is split over the child modules: `exec` runs the actions a
//! `Link` returns, `server` is the fake relay, `media` the fake WebRTC stack, `network` the
//! partitions and restarts, and `impostor` the scripted room members.

mod exec;
mod impostor;
mod media;
mod network;
mod server;

use std::collections::{HashMap, VecDeque};

use guardedsleep_core::link::{
    Link, LinkAction, LinkConfig, LinkEvent, LinkInput, LinkState, LinkStatus,
};
use guardedsleep_core::protocol::{DeviceStatus, Role};
use guardedsleep_core::testing::SealedPeer;
use serde_json::Value;

use super::cfg;

/// What a node's fake WebRTC stack reports as the remote DTLS certificate fingerprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dtls {
    /// The real remote certificate (what libwebrtc reads from `RTCCertificateStats`).
    Honest,
    /// A certificate that is not the one in the remote SDP (a man in the middle terminates DTLS).
    Mismatch,
    /// The platform never reports (stats unavailable).
    Silent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProofFault {
    None,
    /// One hex digit of the MAC is flipped.
    Corrupt,
    /// The message never leaves.
    Withhold,
}

struct Pc {
    fp: String,
    local: bool,
    remote: bool,
    peer: Option<(usize, u32)>,
    closed: bool,
    connected: bool,
    failed: bool,
}

impl Pc {
    fn new(fp: String) -> Self {
        Pc {
            fp,
            local: false,
            remote: false,
            peer: None,
            closed: false,
            connected: false,
            failed: false,
        }
    }

    fn alive(&self) -> bool {
        !(self.closed || self.failed)
    }

    fn described(&self) -> bool {
        self.local && self.remote
    }

    /// Both descriptions are set and the attempt is neither closed nor failed.
    fn negotiated(&self) -> bool {
        self.described() && self.alive()
    }

    fn carries_data(&self) -> bool {
        self.connected && self.alive()
    }
}

pub struct Node {
    pub link: Link,
    pub cfg: LinkConfig,
    pub role: Role,
    pub alive: bool,
    pub net_up: bool,
    pub sock: Option<usize>,
    pcs: HashMap<u32, Pc>,
    pub events: Vec<LinkEvent>,
    /// The output copies (`LinkAction::Output`) this node executed, in order.
    pub outputs: Vec<guardedsleep_core::output::OutputEvent>,
    /// Batches in which an alert effect came after an output copy (must stay 0).
    pub output_order_violations: u32,
    /// Batches that held both an alert effect and an output copy (proves the order check is not
    /// vacuous).
    pub batches_with_alert_and_output: u32,
    pub created: Vec<u32>,
    pub open_signaling_calls: u32,
    pub mic_calls: Vec<bool>,
    /// `(hz, ms, rms)` of every probe tone the core asked for.
    pub probe_tones: Vec<(u32, u64, f64)>,
    pub apply_quiet_calls: u32,
    pub sent_signal_types: Vec<String>,
    /// Every signal this node sent: the decrypted message and the wire payload.
    pub sent: Vec<(Value, Value)>,
    pub restarts: u32,
    /// Extra bytes of SDP, to size the offers and answers like a real browser's.
    pub sdp_pad: usize,
    /// The fake SDPs of this node carry an Opus `rtpmap` and `fmtp` on both audio lines, like a
    /// browser's.
    pub opus_sdp: bool,
    /// Every remote description the core asked this node to apply, as the core emitted it.
    pub remote_sdps: Vec<String>,
    pub max_level: u8,
    pub baby_direction: &'static str,
    /// Direction of the parent's talk line in its answer (`sendonly`, or `inactive` for a parent
    /// without talk support).
    pub parent_talk_direction: &'static str,
    pub dtls: Dtls,
    pub down_since: Option<u64>,
    pub create_times: Vec<u64>,
    /// What this node does to its own `parent_proof` DataChannel messages (a tampered or withheld
    /// proof); the other messages are untouched.
    pub parent_proof: ProofFault,
    /// The same for this node's `baby_proof` messages.
    pub baby_proof: ProofFault,
    /// The same for this node's `pair_proof` messages (the pairing proof of an attempt).
    pub pair_proof: ProofFault,
    /// The actions for mailboxes other than id 0 (which has the fake relay), with the time: the
    /// test answers them by hand.
    pub other_mailbox_log: Vec<(u64, LinkAction)>,
    /// This node never sends its `pin_ack` (a lost acknowledgement).
    pub drop_pin_ack: bool,
    /// This node never sends its `parent_pin`: the baby stays unpinned on a verified attempt.
    pub drop_parent_pin: bool,
    /// This node's heartbeats never reach the peer (one direction of the DataChannel is dead).
    pub drop_heartbeats: bool,
    /// The talk-back actions this node executed, with the time, in order; a `close_attempt` is
    /// logged too so tests can see what came before it.
    pub talk_actions: Vec<(u64, LinkAction)>,
    /// Every attempt action (`create_attempt`, `close_attempt`, `create_offer`, `add_ice_candidate`
    /// and so on) this node executed, with the time, in order.
    pub attempt_log: Vec<(u64, LinkAction)>,
    /// The DataChannel messages this node sent that reached the peer, with the time.
    pub data_sent: Vec<(u64, Value)>,
}

impl Node {
    fn new(cfg: LinkConfig) -> Self {
        Node {
            link: Link::new(cfg.clone()).expect("valid config"),
            role: cfg.role,
            cfg,
            alive: true,
            net_up: true,
            sock: None,
            pcs: HashMap::new(),
            events: Vec::new(),
            outputs: Vec::new(),
            output_order_violations: 0,
            batches_with_alert_and_output: 0,
            created: Vec::new(),
            open_signaling_calls: 0,
            mic_calls: Vec::new(),
            probe_tones: Vec::new(),
            apply_quiet_calls: 0,
            sent_signal_types: Vec::new(),
            sent: Vec::new(),
            restarts: 0,
            sdp_pad: 0,
            opus_sdp: false,
            remote_sdps: Vec::new(),
            max_level: 0,
            baby_direction: "sendonly",
            parent_talk_direction: "sendonly",
            dtls: Dtls::Honest,
            down_since: None,
            create_times: Vec::new(),
            parent_proof: ProofFault::None,
            baby_proof: ProofFault::None,
            pair_proof: ProofFault::None,
            other_mailbox_log: Vec::new(),
            drop_pin_ack: false,
            drop_parent_pin: false,
            drop_heartbeats: false,
            talk_actions: Vec::new(),
            attempt_log: Vec::new(),
            data_sent: Vec::new(),
        }
    }

    fn live_attempts(&self) -> usize {
        self.pcs.values().filter(|p| !p.closed).count()
    }

    /// What this node does to a DataChannel text it is about to send.
    fn data_fault(&self, text: &str) -> ProofFault {
        let withhold = |on: bool| {
            if on {
                ProofFault::Withhold
            } else {
                ProofFault::None
            }
        };
        let table = [
            ("\"pin_ack\"", withhold(self.drop_pin_ack)),
            ("\"parent_pin\"", withhold(self.drop_parent_pin)),
            ("\"heartbeat\"", withhold(self.drop_heartbeats)),
            ("\"parent_proof\"", self.parent_proof),
            ("\"baby_proof\"", self.baby_proof),
            ("\"pair_proof\"", self.pair_proof),
        ];
        table
            .into_iter()
            .find(|(marker, _)| text.contains(marker))
            .map_or(ProofFault::None, |(_, fault)| fault)
    }
}

struct Conn {
    node: usize,
    role: Role,
    client_id: String,
}

enum Item {
    Input(usize, LinkInput),
    Sig(usize, usize, LinkInput),
}

pub struct World {
    pub now: u64,
    pub nodes: Vec<Node>,
    conns: Vec<Option<Conn>>,
    queue: VecDeque<Item>,
    delayed: Vec<(u64, usize, usize, LinkInput)>,
    /// TCP semantics: signaling bytes wait out a short partition instead of vanishing.
    held_to_node: Vec<(usize, usize, Value)>,
    held_to_server: Vec<(usize, String)>,
    kill_timers: Vec<(u64, usize, usize)>,
    pub parent_cap: usize,
    pub dead_after_ms: u64,
    pub pc_fail_after_ms: u64,
    pub block_media: bool,
    /// The relay answers every `hello` with `UNSUPPORTED_PROTOCOL`.
    pub reject_hello: bool,
    /// Signals of node `from` with decrypted type `message` that the relay drops (`delay_ms`
    /// `None`) or delivers late.
    pub signal_faults: Vec<SignalFault>,
    next_client: u32,
    fp_seq: u32,
    pub server_signal_log: Vec<(String, Value)>,
    /// Every frame any node sent to the server, in order (node, text).
    pub frames: Vec<(usize, String)>,
    /// Executed actions that matter for ordering: `pinned:<node>` for a `ParentPinned` event and
    /// `pin:<node>` for the DataChannel message that carries the secret, in execution order.
    pub order: Vec<String>,
    pub impostors: Vec<Impostor>,
}

/// What the relay does to the signals of one sender and message type.
pub struct SignalFault {
    pub from: usize,
    pub message: &'static str,
    pub delay_ms: Option<u64>,
}

/// A room member that holds the PSK but is no `Link`: scripted by the test.
pub struct Impostor {
    pub id: String,
    pub peer: SealedPeer,
    sock: usize,
    inbox: Vec<Value>,
}

impl World {
    pub fn empty() -> Self {
        World {
            now: 0,
            nodes: Vec::new(),
            conns: Vec::new(),
            queue: VecDeque::new(),
            delayed: Vec::new(),
            held_to_node: Vec::new(),
            held_to_server: Vec::new(),
            kill_timers: Vec::new(),
            parent_cap: 1,
            dead_after_ms: 20_000,
            pc_fail_after_ms: 30_000,
            block_media: false,
            reject_hello: false,
            signal_faults: Vec::new(),
            next_client: 0,
            fp_seq: 0,
            server_signal_log: Vec::new(),
            frames: Vec::new(),
            order: Vec::new(),
            impostors: Vec::new(),
        }
    }

    /// Baby is node 0, parent node 1; neither is started.
    pub fn pair(baby_psk: &[u8], parent_psk: &[u8]) -> Self {
        let mut w = Self::empty();
        w.add_node(cfg(Role::Baby, baby_psk));
        w.add_node(cfg(Role::Parent, parent_psk));
        w
    }

    /// A pair whose parent already connected during this monitoring session (a resumed run), so
    /// level 2 and 3 apply instead of the not-connected chain.
    pub fn resumed_pair(baby_psk: &[u8], parent_psk: &[u8]) -> Self {
        let mut w = Self::empty();
        w.add_node(cfg(Role::Baby, baby_psk));
        let mut parent = cfg(Role::Parent, parent_psk);
        parent.connected_since_start = true;
        w.add_node(parent);
        w
    }

    pub fn add_node(&mut self, mut cfg: LinkConfig) -> usize {
        // Every node draws its own session and nonces.
        cfg.seed = vec![0x40 + self.nodes.len() as u8; 32];
        self.nodes.push(Node::new(cfg));
        self.nodes.len() - 1
    }

    // ---- driving ---------------------------------------------------------------------------

    pub fn start(&mut self, n: usize, entropy: u64) {
        self.input(n, LinkInput::Start { entropy });
    }

    pub fn input(&mut self, n: usize, input: LinkInput) {
        self.enqueue(n, input);
        self.drain();
    }

    pub fn stop(&mut self, n: usize) {
        self.input(n, LinkInput::Stop);
    }

    pub fn advance(&mut self, total_ms: u64) {
        self.advance_by(total_ms, 500);
    }

    pub fn advance_by(&mut self, total_ms: u64, step_ms: u64) {
        let end = self.now + total_ms;
        while self.now < end {
            let step = step_ms.min(end - self.now);
            self.now += step;
            self.step();
        }
    }

    fn step(&mut self) {
        self.release_due_signals();
        self.expire_kill_timers();
        self.pc_failures();
        self.connect_all();
        self.tick_alive();
        self.drain();
        self.check_invariants();
    }

    fn release_due_signals(&mut self) {
        let now = self.now;
        let due: Vec<_> = self
            .delayed
            .iter()
            .filter(|d| d.0 <= now)
            .cloned()
            .collect();
        self.delayed.retain(|d| d.0 > now);
        for (_, n, s, input) in due {
            self.queue.push_back(Item::Sig(n, s, input));
        }
    }

    /// A socket of a partitioned node dies on the server side once its timer is due.
    fn expire_kill_timers(&mut self) {
        let now = self.now;
        let kills: Vec<_> = self
            .kill_timers
            .iter()
            .filter(|k| k.0 <= now)
            .cloned()
            .collect();
        self.kill_timers.retain(|k| k.0 > now);
        for (_, n, s) in kills {
            if !self.nodes[n].net_up && self.has_conn(s) {
                self.remove_conn(s);
            }
        }
    }

    fn tick_alive(&mut self) {
        for n in 0..self.nodes.len() {
            if self.nodes[n].alive {
                self.enqueue(n, LinkInput::Tick);
            }
        }
    }

    /// Phones sleeping: the clock jumps without any tick in between.
    pub fn jump(&mut self, ms: u64) {
        self.now += ms;
    }

    fn enqueue(&mut self, n: usize, input: LinkInput) {
        self.queue.push_back(Item::Input(n, input));
    }

    /// Queues an input that arrives over signaling socket `s` and is dropped if `n` has left it.
    fn enqueue_sig(&mut self, n: usize, s: usize, input: LinkInput) {
        self.queue.push_back(Item::Sig(n, s, input));
    }

    fn drain(&mut self) {
        while let Some(item) = self.queue.pop_front() {
            match item {
                Item::Input(n, input) => self.deliver(n, input),
                Item::Sig(n, s, input) => {
                    if self.nodes[n].sock == Some(s) {
                        self.deliver(n, input);
                    }
                }
            }
        }
    }

    fn deliver(&mut self, n: usize, input: LinkInput) {
        if !self.nodes[n].alive {
            return;
        }
        let trace = std::env::var("GS_TRACE").is_ok();
        if trace {
            println!("{:>7} n{n} <- {input:?}", self.now);
        }
        let acts = self.nodes[n].link.handle(self.now, input);
        if trace {
            for a in &acts {
                println!("        n{n} -> {a:?}");
            }
        }
        self.exec(n, acts);
    }

    fn check_invariants(&self) {
        for (i, node) in self.nodes.iter().enumerate() {
            let live = node.live_attempts();
            assert!(live <= 1, "node {i} has {live} live attempts");
        }
    }

    // ---- observation -----------------------------------------------------------------------

    pub fn status(&self, n: usize) -> LinkStatus {
        self.nodes[n]
            .link
            .status()
            .cloned()
            .unwrap_or_else(|| panic!("node {n} has no status"))
    }

    pub fn state(&self, n: usize) -> LinkState {
        self.status(n).state
    }

    pub fn mark(&self, n: usize) -> usize {
        self.nodes[n].events.len()
    }

    pub fn events_since(&self, n: usize, mark: usize) -> &[LinkEvent] {
        &self.nodes[n].events[mark..]
    }

    pub fn count_events(&self, n: usize, mark: usize, pred: impl Fn(&LinkEvent) -> bool) -> usize {
        self.events_since(n, mark)
            .iter()
            .filter(|e| pred(e))
            .count()
    }

    pub fn live_attempts(&self, n: usize) -> usize {
        self.nodes[n].live_attempts()
    }

    pub fn reset_max_level(&mut self, n: usize) {
        self.nodes[n].max_level = 0;
    }

    /// Starts both nodes and runs 5 s without asserting that they connected.
    pub fn start_pair(&mut self) {
        self.start(super::BABY, 1);
        self.start(super::PARENT, 2);
        self.advance(5_000);
    }

    pub fn connect_pair(&mut self) {
        self.start_pair();
        assert_eq!(self.state(super::BABY), LinkState::Connected);
        assert_eq!(self.state(super::PARENT), LinkState::Connected);
    }

    /// The decrypted messages of type `ty` that node `n` sent, oldest first.
    pub fn sent_of(&self, n: usize, ty: &str) -> Vec<(Value, Value)> {
        self.nodes[n]
            .sent
            .iter()
            .filter(|(m, _)| m["type"] == ty)
            .cloned()
            .collect()
    }

    /// Chooses what node `n` reports as the remote DTLS fingerprint from now on.
    pub fn set_dtls(&mut self, n: usize, dtls: Dtls) {
        self.nodes[n].dtls = dtls;
    }

    pub fn status_input(&mut self, n: usize, status: DeviceStatus) {
        self.input(n, LinkInput::DeviceStatus { status });
    }
}
