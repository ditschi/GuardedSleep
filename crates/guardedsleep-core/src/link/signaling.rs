//! The transport of the relay mailboxes: opening and closing the sockets (the platform owns
//! them, the core owns the addresses and the timing), the relay's frames and the backoff of a
//! mailbox that fails (`signaling-mailboxes`).

use super::LinkAction;
use super::constants::{
    LONG_CAP_MS, MAX_MEMBERS, MAX_SIGNALING_FRAME_BYTES, SIGNALING_DEAD_MS,
    SIGNALING_OPEN_TIMEOUT_MS, SIGNALING_PING_MS,
};
use super::inbound::Origin;
use super::presence::take_fresh_peers;
use super::state::Link;
use crate::mailbox::{ListenerRole, MailboxId, MailboxKind, MailboxState};
use crate::pairing::{AdmissionChallenge, admission_mac, derive_admission_key};
use crate::protocol::{
    IceServersFrame, Member, ServerMessage, encode_admit, encode_hello, encode_ping,
    parse_challenge, parse_server_message,
};
use serde_json::Value;

impl Link {
    /// The ids of every relay mailbox (an id is its position in the set).
    pub(super) fn relay_ids(&self) -> Vec<MailboxId> {
        self.mb.relays.iter().map(|m| m.id).collect()
    }

    /// Starts opening relay mailbox `id` (its socket is the platform's, the address is ours).
    pub(super) fn open_relay(&mut self, id: MailboxId, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(m) = self.mb.get_mut(id) else {
            return;
        };
        m.state = MailboxState::Opening;
        m.changed_at = now;
        out.push(LinkAction::OpenMailbox {
            id: m.id,
            kind: m.kind,
            url: m.url.clone(),
        });
    }

    /// Closes the socket of relay mailbox `id` if one is open and forgets what the relay told us.
    pub(super) fn close_relay(&mut self, id: MailboxId, out: &mut Vec<LinkAction>) {
        let Some(m) = self.mb.get_mut(id) else {
            return;
        };
        if m.state != MailboxState::Closed {
            out.push(LinkAction::CloseMailbox { id: m.id });
        }
        m.state = MailboxState::Closed;
        m.client_id = None;
        m.members.clear();
        m.known_peers.clear();
        m.announced.clear();
        m.peer_client = None;
        m.here_sent = 0;
        m.admit_sent = false;
    }

    pub(super) fn close_all_relays(&mut self, out: &mut Vec<LinkAction>) {
        for id in self.relay_ids() {
            self.close_relay(id, out);
        }
    }

    /// The socket of relay mailbox `id` opened: introduce ourselves with `hello`.
    pub(super) fn on_signaling_opened(&mut self, id: MailboxId, out: &mut Vec<LinkAction>) {
        let now = self.now;
        if self
            .mb
            .get(id)
            .is_none_or(|m| m.state != MailboxState::Opening)
        {
            return;
        }
        if self.probing() {
            // Reachable: it connected. A ping and nothing else, then the sockets are closed again.
            out.push(LinkAction::mailbox_send(id, encode_ping()));
            self.finish_probe(true, out);
            return;
        }
        if let Some(m) = self.mb.get_mut(id) {
            m.state = MailboxState::Open;
            m.last_rx = now;
            m.last_ping = now;
        }
        // A LAN mailbox is a Required relay: it speaks first with a `challenge`, and `admit`
        // (without a room id) replaces `hello`.
        if self
            .mb
            .get(id)
            .is_some_and(|m| m.kind == MailboxKind::Relay)
        {
            out.push(LinkAction::mailbox_send(
                id,
                encode_hello(self.cfg.role, &self.room),
            ));
        }
        // A request already travelling over another mailbox stays valid (`Parallel mailboxes`).
        let kept = self.flow.outstanding.take().filter(|_| self.peer_ready());
        self.immediate_retry();
        self.flow.outstanding = kept;
    }

    /// The socket of mailbox `id` closed or failed to open.
    pub(super) fn on_signaling_closed(&mut self, id: MailboxId, out: &mut Vec<LinkAction>) {
        if self
            .mb
            .get(id)
            .is_none_or(|m| m.state == MailboxState::Closed)
        {
            return;
        }
        if self.probing() {
            self.on_probe_mailbox_closed(id, out);
        } else {
            self.signaling_down(id, false, out);
        }
    }

    /// Mailbox `id` is gone or unusable: close it (`emit_close`: the platform still holds the
    /// socket) and schedule its reopening on the backoff.
    pub(super) fn signaling_down(
        &mut self,
        id: MailboxId,
        emit_close: bool,
        out: &mut Vec<LinkAction>,
    ) {
        if !emit_close && let Some(m) = self.mb.get_mut(id) {
            // The platform already closed it: no `close_mailbox` to emit.
            m.state = MailboxState::Closed;
        }
        self.close_relay(id, out);
        // Losing one mailbox must not reset the setup while another one still reaches the peer
        // (`link-supervision`, "Parallel mailboxes"): a flapping relay would otherwise drop the
        // parent's `request_offer` again and again while the baby's attempt waits for its answer
        // until the attempt timeout. Only when no mailbox reaches the peer is the state stale.
        if !self.peer_ready() {
            self.flow.outstanding = None;
            self.flow.pending_request = None;
        }
        let failures = self.mb.get(id).map_or(0, |m| m.failures);
        let wait = self.delay(failures);
        if let Some(m) = self.mb.get_mut(id) {
            m.next_open_at = self.now + wait;
            m.failures += 1;
        }
    }

    /// One inbound frame of relay mailbox `id`.
    pub(super) fn on_signaling_text(
        &mut self,
        id: MailboxId,
        text: &str,
        out: &mut Vec<LinkAction>,
    ) {
        if text.len() > MAX_SIGNALING_FRAME_BYTES {
            return;
        }
        if self.on_challenge(id, text, out) {
            return;
        }
        let Some(msg) = self.accept_frame(id, text) else {
            return;
        };
        self.dispatch_message(id, msg, out);
    }

    fn dispatch_message(&mut self, id: MailboxId, msg: ServerMessage, out: &mut Vec<LinkAction>) {
        match msg {
            ServerMessage::Welcome {
                client_id,
                room_id,
                ice_servers,
            } => {
                self.on_welcome(id, client_id, room_id.as_deref(), ice_servers);
            }
            ServerMessage::Members { peers } => self.on_members(id, peers, out),
            ServerMessage::Signal { from, payload } => {
                self.on_relayed_signal(id, &from, &payload, out)
            }
            ServerMessage::Error { code, .. } => self.on_server_error(id, &code, out),
            ServerMessage::IceServers(frame) => self.on_ice_servers_frame(id, frame),
            ServerMessage::Peer { .. } | ServerMessage::Pong => {}
        }
    }

    /// Notes that relay `id` was heard from and parses its frame; a frame of a mailbox that holds
    /// no socket, or one that is no relay message, is dropped.
    fn accept_frame(&mut self, id: MailboxId, text: &str) -> Option<ServerMessage> {
        let now = self.now;
        let m = self.mb.get_mut(id)?;
        if !matches!(m.state, MailboxState::Open | MailboxState::Joined) {
            return None;
        }
        let msg = parse_server_message(text)?;
        // Only a frame that parsed shows the relay alive; junk must not hold a dead mailbox open.
        m.last_rx = now;
        Some(msg)
    }

    /// A LAN mailbox's `challenge`: answer it once per connection with `admit`, proving the PSK
    /// without naming a room. Returns whether the frame was such a challenge (one on a relay
    /// mailbox is dropped like any other junk).
    fn on_challenge(&mut self, id: MailboxId, text: &str, out: &mut Vec<LinkAction>) -> bool {
        let role = self.cfg.role;
        let Some(m) = self.mb.get_mut(id) else {
            return false;
        };
        if m.kind != MailboxKind::Lan || m.state != MailboxState::Open {
            return false;
        }
        let Some(nonce) = parse_challenge(text) else {
            return false;
        };
        m.last_rx = self.now;
        if !m.admit_sent
            && let Some(mac) = admission_mac(
                &derive_admission_key(&self.psk),
                &AdmissionChallenge {
                    nonce: &nonce,
                    role,
                },
            )
        {
            m.admit_sent = true;
            out.push(LinkAction::mailbox_send(id, encode_admit(role, &mac)));
        }
        true
    }

    /// The relay accepted our `hello` or `admit`: the mailbox is joined. A relay names our room;
    /// a LAN relay's `welcome` carries none (the admission key already identified the pairing),
    /// so a LAN mailbox that sent `admit` joins without one, and a room id it does name must
    /// still be ours.
    fn on_welcome(
        &mut self,
        id: MailboxId,
        client_id: String,
        room_id: Option<&str>,
        ice_servers: Option<Vec<String>>,
    ) {
        let Some(m) = self.mb.get_mut(id) else {
            return;
        };
        let room_ok = match (m.kind, room_id) {
            (_, Some(r)) => r == self.room,
            (MailboxKind::Lan, None) => m.admit_sent,
            (MailboxKind::Relay, None) => false,
        };
        if m.state != MailboxState::Open || !room_ok {
            return;
        }
        m.ice.on_welcome(m.host.as_ref(), ice_servers);
        m.state = MailboxState::Joined;
        m.changed_at = self.now;
        m.client_id = Some(client_id);
        m.failures = 0;
        m.unsupported = false;
        // Our own listener speaking our version says nothing about the servers.
        if m.listener == ListenerRole::None {
            self.outage.update_required = false;
        }
    }

    /// The room of relay `id` changed: note the members, announce ourselves to new ones and
    /// react to the peer appearing or going.
    fn on_members(&mut self, id: MailboxId, peers: Vec<Member>, out: &mut Vec<LinkAction>) {
        if self
            .mb
            .get(id)
            .is_none_or(|m| m.state != MailboxState::Joined)
        {
            return;
        }
        let was_present = self.any_peer_present();
        let fresh = self.record_members(id, peers);
        let present = self.any_peer_present();
        if present && !was_present {
            // Reappearing is attacker-influenceable, so it never lifts the mismatch hold.
            self.immediate_retry();
        }
        if !present {
            self.flow.outstanding = None;
            self.outage.stop_pending_absence = false;
        }
        // Presence over this relay: the room membership is the trigger, the sealed `here`
        // carries the session (design section 2).
        for client in fresh {
            self.announce(id, &client, out);
        }
    }

    /// Stores the members of relay `id` (without ourselves) and returns the client ids of the
    /// peer-role members that were not there before.
    fn record_members(&mut self, id: MailboxId, peers: Vec<Member>) -> Vec<String> {
        let other = self.other_role();
        let Some(m) = self.mb.get_mut(id) else {
            return Vec::new();
        };
        let me = m.client_id.clone();
        m.members = peers
            .into_iter()
            .take(MAX_MEMBERS)
            .filter(|x| Some(&x.client_id) != me.as_ref())
            .collect();
        let others: Vec<String> = m
            .members
            .iter()
            .filter(|x| x.role == other)
            .map(|x| x.client_id.clone())
            .collect();
        let fresh = take_fresh_peers(m, &others, self.now);
        // The confirmed session counts only while its member is in the room.
        if m.peer_client
            .as_ref()
            .is_some_and(|pc| !others.contains(pc))
        {
            m.peer_client = None;
        }
        if !fresh.is_empty() {
            m.here_sent = 0;
        }
        m.known_peers = others;
        fresh
    }

    fn on_relayed_signal(
        &mut self,
        id: MailboxId,
        from: &str,
        payload: &Value,
        out: &mut Vec<LinkAction>,
    ) {
        if self
            .mb
            .get(id)
            .is_some_and(|m| m.state == MailboxState::Joined)
        {
            let origin = Origin {
                relay: id,
                client: from,
            };
            self.on_envelope(&origin, payload, out);
        }
    }

    fn on_server_error(&mut self, id: MailboxId, code: &str, out: &mut Vec<LinkAction>) {
        match code {
            "UNSUPPORTED_PROTOCOL" => self.on_unsupported_protocol(id, out),
            // The relay refused one send for want of a target; the mailbox is healthy and the
            // next send goes out, so nothing closes and no state changes.
            "SIGNAL_TARGET_REQUIRED" => {}
            // Retryable at the signaling layer (BABY_TAKEN, PARENT_CAP, rate limits, ...).
            _ => self.signaling_down(id, true, out),
        }
    }

    fn on_ice_servers_frame(&mut self, id: MailboxId, frame: IceServersFrame) {
        let now = self.clock();
        if let Some(m) = self.mb.get_mut(id)
            && m.state == MailboxState::Joined
        {
            m.ice.on_ice_servers(now, m.host.as_ref(), frame);
        }
    }

    /// Only the reply to our `hello` (before `welcome`) can mean "your version is not supported";
    /// the same error later is a forgery or noise and must not touch a running link. A verified
    /// attempt keeps running (the media path does not need the relay), so there the error only
    /// closes signaling and leaves a sticky `update_required` hint. The same holds for any link
    /// that verified in this run or before (`paired_before`): a malicious relay must not turn an
    /// outage into a silent terminal state, so escalation continues from `last_alive` and
    /// signaling is retried on the long backoff. Only a link that never verified is terminal.
    fn on_unsupported_protocol(&mut self, id: MailboxId, out: &mut Vec<LinkAction>) {
        if self
            .mb
            .get(id)
            .is_none_or(|m| m.state != MailboxState::Open)
        {
            return;
        }
        if let Some(m) = self.mb.get_mut(id) {
            m.unsupported = true;
        }
        // One relay of several that is too old or too new says nothing about the others: the
        // link is only unsupported when every relay of the pairing refuses it.
        let server = self
            .mb
            .get(id)
            .is_some_and(|m| m.listener == ListenerRole::None);
        let all = server && self.mb.servers().all(|m| m.unsupported);
        if !self.outage.ever_verified && all {
            self.terminal("update_required", out);
            return;
        }
        if all {
            self.outage.update_required = true;
        }
        self.signaling_down(id, true, out);
        if let Some(m) = self.mb.get_mut(id) {
            m.next_open_at = self.now + LONG_CAP_MS;
        }
    }

    /// Keeps the mailboxes alive: opens the closed ones when their backoff is over, gives up on
    /// the ones that do not open or go quiet, and pings the others. While an attempt is verified
    /// the mailboxes are closed on purpose and only the reachability check runs.
    pub(super) fn signaling_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        if self.live_verified() {
            return self.probe_housekeeping(out);
        }
        for id in self.relay_ids() {
            self.mailbox_housekeeping(id, out);
        }
    }

    fn mailbox_housekeeping(&mut self, id: MailboxId, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(m) = self.mb.get(id) else {
            return;
        };
        let (state, due, changed_at) = (m.state, now >= m.next_open_at, m.changed_at);
        match state {
            MailboxState::Closed if due && self.may_open(id) => self.open_relay(id, out),
            MailboxState::Opening
                if now.saturating_sub(changed_at) >= SIGNALING_OPEN_TIMEOUT_MS =>
            {
                self.signaling_down(id, true, out)
            }
            MailboxState::Joined if self.unproven_candidate_expired(id) => {
                self.close_relay(id, out)
            }
            MailboxState::Open | MailboxState::Joined => self.keep_alive(id, out),
            _ => {}
        }
    }

    fn keep_alive(&mut self, id: MailboxId, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(m) = self.mb.get_mut(id) else {
            return;
        };
        if now.saturating_sub(m.last_rx) >= SIGNALING_DEAD_MS {
            return self.signaling_down(id, true, out);
        }
        if now.saturating_sub(m.last_ping) >= SIGNALING_PING_MS {
            m.last_ping = now;
            out.push(LinkAction::mailbox_send(id, encode_ping()));
        }
    }
}
