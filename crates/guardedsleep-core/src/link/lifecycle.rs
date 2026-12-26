//! `start`, `stop`, the terminal state and the acknowledgements: the steps that begin or end a
//! run of the link (ADR-017 §7).

use super::LinkAction;
use super::constants::ACK_MS;
use super::event::{LinkEvent, emit};
use super::rng::SplitMix64;
use super::secret::SecretBytes;
use super::state::{Link, Mode};
use crate::mailbox::{ListenerRole, MailboxState};
use crate::protocol::{DataMessage, Role, SignalPayload};

impl Link {
    /// A link that is running (not released, not stopped).
    pub(crate) fn is_active(&self) -> bool {
        self.mode == Mode::Running
    }

    /// Starts a run: the state is rebuilt around the live CSPRNG, keeping what survives a stop.
    pub(super) fn on_start(&mut self, entropy: u64, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let mut cfg = self.cfg.clone();
        cfg.paired_before = self.outage.ever_verified;
        // Only the first start of this object may be a resume; a later start is a user start.
        if self.has_started {
            cfg.connected_since_start = false;
        }
        // A pin made in an earlier run of this object carries over.
        cfg.pinned_parent = self.trust.pin.as_ref().map(SecretBytes::to_parent_secret);
        // The seed was consumed in `new`; the generator carries over into the fresh state.
        // A failed build leaves the generator in place.
        let Ok(mut fresh) = Link::build(cfg, &mut self.csprng) else {
            return;
        };
        fresh.now = now;
        fresh.mode = Mode::Running;
        fresh.has_started = true;
        fresh.rng = SplitMix64(entropy);
        // Hub members keep the hub's nonce of this run across the rebuild.
        fresh.hub_nonce = self.hub_nonce;
        fresh.audio.event_nonce = self.hub_nonce;
        fresh.audio.hub_gated = self.audio.hub_gated;
        fresh.started_at = now;
        fresh.chain.t0 = now;
        fresh.outage.last_success_at = now;
        fresh.flow.next_try_at = now;
        fresh.flow.next_handle = self.flow.next_handle;
        fresh.outage.last_status = self.outage.last_status.take();
        fresh.trust.pin_unacked = self.trust.pin_unacked;
        fresh.trust.window_until = self.trust.window_until;
        fresh.trust.drawn_in_run = self.trust.drawn_in_run;
        // A pending invite link keeps holding its first pin across the hub's start.
        fresh.trust.hold = self.trust.hold;
        fresh.trust.last_parent_warn = self.trust.last_parent_warn;
        fresh.trust.check = self.trust.check.take();
        fresh.talk = self.talk.carry_over();
        // The platform reports its listener only when it starts or moves, maybe while this link
        // was not running.
        fresh.own_lan = self.own_lan.take();
        if let (Some(own), Some(_)) = (&fresh.own_lan, self.mb.current_listener()) {
            let slot = fresh.mb.listener_slot(own);
            fresh.mb.set_listener(slot, own);
        }
        fresh.sync_session_pin();
        *self = fresh;
        self.show_check_code(entropy, out);
        for id in self.relay_ids() {
            // The own address without a path into the listener stays closed, see `may_open`.
            let kept_off = self
                .mb
                .get(id)
                .is_some_and(|m| m.listener == ListenerRole::None && self.is_own_address(&m.url));
            if !kept_off {
                self.open_relay(id, out);
            }
        }
    }

    pub(super) fn on_stop(&mut self, out: &mut Vec<LinkAction>) {
        if self.mode == Mode::Running {
            self.end_talk_for_stop(out);
            self.announce_stop(out);
            self.wind_down(out);
        }
        self.become_idle(out);
    }

    /// Closes the attempt and the mailboxes and switches the microphone off.
    fn wind_down(&mut self, out: &mut Vec<LinkAction>) {
        self.close_live(out);
        self.close_all_relays(out);
        if self.audio.mic_enabled {
            self.audio.mic_enabled = false;
            out.push(LinkAction::SetMicEnabled { enabled: false });
        }
    }

    fn become_idle(&mut self, out: &mut Vec<LinkAction>) {
        self.end_gate_request(out);
        self.end_gate_undo(out);
        self.mode = Mode::Idle;
        self.outage.peer_stopped = false;
        self.outage.stop_pending_absence = false;
        self.outage.ack_until = None;
        self.flow.outstanding = None;
        self.flow.pending_request = None;
    }

    /// Baby hub member: lets go of the parent without telling it. The attempt and the mailboxes
    /// close and no stop notice goes out, so the parent sees an outage and escalates on its own
    /// phone (never `peer_stopped`). The link idles until the hub starts it again.
    pub(crate) fn release(&mut self, now_ms: u64) -> Vec<LinkAction> {
        self.now = now_ms.max(self.now);
        let mut out = Vec::new();
        if self.mode == Mode::Running {
            self.wind_down(&mut out);
        }
        self.become_idle(&mut out);
        out
    }

    /// Baby hub member: the trusted parent asks the hub to let the released links join again.
    pub(super) fn on_peer_reopen_join(&mut self) {
        if self.hub_nonce.is_some() {
            self.audio.rejoin_asked = true;
        }
    }

    /// Hub: the rejoin request this link received, once.
    pub(crate) fn take_rejoin_request(&mut self) -> bool {
        std::mem::take(&mut self.audio.rejoin_asked)
    }

    /// Tell the peer this is a deliberate stop, over the DataChannel and over signaling.
    fn announce_stop(&mut self, out: &mut Vec<LinkAction>) {
        if self.live_verified() {
            self.send_app(&DataMessage::StopNotice, out);
        }
        // Sealed and bound to the peer's confirmed session: without one there is nobody who could
        // act on it, and a stop to a stale session would be ignored anyway.
        self.send_payload(&SignalPayload::StopNotice, out);
    }

    pub(super) fn terminal(&mut self, key: &str, out: &mut Vec<LinkAction>) {
        // A terminal state renders without alarm and zeroes the level, so a link that ever proved
        // the key must stay running; only the explicit user stop ends it.
        if self.outage.ever_verified {
            return;
        }
        self.close_live(out);
        self.close_all_relays(out);
        self.end_gate_request(out);
        self.end_gate_undo(out);
        self.mode = Mode::Failed(key.to_owned());
    }

    /// The platform's network changed or came back: retry at once, with a fresh backoff.
    pub(super) fn on_network_available(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        // Platform-originated, so it may also lift the post-mismatch hold.
        self.flow.hold_until = 0;
        for m in &mut self.mb.relays {
            if m.state == MailboxState::Closed {
                m.failures = 0;
                m.next_open_at = now;
            }
        }
        if self.flow.live.as_ref().is_some_and(|l| !self.trusted(l)) {
            self.close_live(out);
        }
        self.immediate_retry();
    }

    /// Parent: "I'm checking" mutes levels 2-3 for [`ACK_MS`].
    pub(super) fn on_acknowledge(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent || self.ack_active() {
            return;
        }
        if self.current_level() >= 2 {
            let until = self.now + ACK_MS;
            self.outage.ack_until = Some(until);
            emit(out, LinkEvent::AlarmAcknowledged { until_ms: until });
        }
    }

    fn ack_active(&self) -> bool {
        self.outage.ack_until.is_some_and(|until| self.now < until)
    }

    /// Parent: "OK, stop here too" on the notice that the baby stopped on purpose. Stops the link
    /// only while it is still `peer_stopped` and no new attempt has begun; ignored otherwise (a
    /// stale tap after the baby started a new session must not stop monitoring).
    pub(super) fn on_acknowledge_peer_stopped(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent || !self.outage.peer_stopped {
            return;
        }
        // `peer_stopped` stays set until a new attempt is verified, so it alone cannot tell a tap
        // on the notice from a stale one. `stop_peer` closed the live attempt, so a live attempt
        // now means the restarted baby's new session is already being set up: the parent keeps
        // monitoring.
        if self.has_unfinished_attempt() {
            return;
        }
        self.on_stop(out);
    }
}
