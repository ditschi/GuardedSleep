//! What runs after every input: the timers of both roles, the start of the next attempt and the
//! status. Call `tick` at least every 500 ms while monitoring; Doze gaps are time jumps.

use super::event::{LinkEvent, emit};
use super::levels::round4;
use super::state::{Link, Mode, Phase};
use super::{LinkAction, LinkState};
use crate::attempt::DEFAULT_ATTEMPT_TIMEOUT_MS;
use crate::protocol::{Role, SignalPayload};

impl Link {
    pub(super) fn pump(&mut self, out: &mut Vec<LinkAction>) {
        if self.mode == Mode::Running {
            self.run_timers(out);
        }
        // A timer may have ended the run (a terminal state): the scheduler only runs while it goes on.
        if self.mode == Mode::Running {
            self.expire_request();
            self.expire_gate_request(out);
            self.expire_gate_undo(out);
            self.schedule(out);
            self.mic_housekeeping(out);
        }
        self.report_quality(out);
        self.refresh_status(out);
        self.emit_chime(out);
    }

    /// The chime follows the connected status, so a screen never hears it before it shows it.
    fn emit_chime(&mut self, out: &mut Vec<LinkAction>) {
        if self.outage.chime_due
            && self
                .outage
                .last_status
                .as_ref()
                .is_some_and(|s| s.state == LinkState::Connected)
        {
            self.outage.chime_due = false;
            emit(out, LinkEvent::ConnectedChime);
        }
    }

    fn run_timers(&mut self, out: &mut Vec<LinkAction>) {
        self.noise_housekeeping(out);
        self.talk_housekeeping(out);
        self.sync_stale_session_pin();
        self.signaling_housekeeping(out);
        self.here_housekeeping(out);
        self.ice_housekeeping(out);
        self.resend_housekeeping(out);
        self.publish_heartbeat_level();
        self.check_proof_deadline(out);
        self.tick_attempt(out);
        self.chain_housekeeping(out);
    }

    /// The first-pairing window may have closed since the session layer was told what to require.
    fn sync_stale_session_pin(&mut self) {
        if self.trust.pin.is_some() && self.requires_peer_tag() != self.trust.session_requires_tag {
            self.sync_session_pin();
        }
    }

    /// Baby: the sound level goes into the heartbeats the live attempt sends.
    fn publish_heartbeat_level(&mut self) {
        if self.cfg.role != Role::Baby {
            return;
        }
        let shown = self.sound_level_visible();
        let fresh = shown && self.level_is_fresh();
        let rms = fresh.then(|| round4(self.audio.gate.last_rms()));
        let loud = shown && self.audio.gate.is_loud();
        let active = shown && self.audio.activity.is_active(self.clock());
        if let Some(l) = self.flow.live.as_mut() {
            l.attempt.set_heartbeat_active(active);
            l.attempt.set_heartbeat_rms(rms);
            l.attempt.set_heartbeat_loud(loud);
        }
    }

    /// The sound level is not for a parent that has not proven itself: with a pinned parent it
    /// stays out of the heartbeats until the attempt is trusted (the heartbeat sent at
    /// verification included). During a talk's noise pause the level is the baby's own speaker:
    /// no level at all.
    fn sound_level_visible(&self) -> bool {
        if self.trust.pin.is_some() && !self.live_verified() {
            return false;
        }
        !self.talk.paused()
    }

    fn check_proof_deadline(&mut self, out: &mut Vec<LinkAction>) {
        if let Phase::Refusing { until } = self.trust.phase {
            // The linger is over, or the parent closed the attempt first.
            if self.now >= until || self.flow.live.is_none() {
                self.close_live(out);
            }
            return;
        }
        let Some(due) = self.trust.proof_due else {
            return;
        };
        if self.now < due || self.waits_for_the_inviter() {
            return;
        }
        match self.cfg.role {
            Role::Baby => self.refuse_parent("parent_proof_missing", out),
            Role::Parent => self.refuse_baby("baby_proof_missing", out),
        }
    }

    /// An invite waits for a person: the pending baby link holds the joiner's pin, and the joining
    /// parent waits for the acknowledgement inside its invite window. Neither is a missing proof
    /// (`parent-invite`, "invitee-waits-for-the-inviter"); the invite windows bound the wait.
    fn waits_for_the_inviter(&self) -> bool {
        match self.cfg.role {
            Role::Baby => self.trust.held.is_some(),
            Role::Parent => self.trust.window_until.is_some() && self.parent_unacked(),
        }
    }

    fn tick_attempt(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.clock();
        if let Some(live) = self.flow.live.as_mut() {
            let events = live.attempt.tick(now);
            self.process(events, out);
        }
    }

    /// A `request_offer` nobody answered in time counts as a failed try.
    fn expire_request(&mut self) {
        let now = self.now;
        if self
            .flow
            .outstanding
            .as_ref()
            .is_some_and(|(deadline, _)| now >= *deadline)
        {
            self.flow.outstanding = None;
            if self.flow.live.is_none() {
                self.try_failed();
            }
        }
    }

    /// Starts the next attempt when the peer is ready and the backoff is over.
    fn schedule(&mut self, out: &mut Vec<LinkAction>) {
        if !self.peer_ready() {
            self.flow.ready_since = None;
        }
        if !self.can_start_attempt() {
            return;
        }
        match self.cfg.role {
            Role::Baby => self.schedule_baby(out),
            Role::Parent => self.schedule_parent(out),
        }
    }

    fn can_start_attempt(&self) -> bool {
        if self.flow.live.is_some() || !self.peer_ready() {
            return false;
        }
        if self.outage.peer_stopped && self.outage.stop_pending_absence {
            return false;
        }
        self.now >= self.flow.next_try_at
    }

    /// Baby: offer on a parent's request, or unasked after the grace.
    fn schedule_baby(&mut self, out: &mut Vec<LinkAction>) {
        if self.flow.pending_request.is_none() && !self.baby_offer_grace_over() {
            return;
        }
        self.start_baby_attempt(out);
    }

    /// Parent: ask the baby for an offer, once per try.
    fn schedule_parent(&mut self, out: &mut Vec<LinkAction>) {
        if self.flow.outstanding.is_some() {
            return;
        }
        let aid = self.fresh_aid();
        self.send_payload(&SignalPayload::RequestOffer { aid: aid.clone() }, out);
        self.flow.outstanding = Some((self.now + DEFAULT_ATTEMPT_TIMEOUT_MS, aid));
    }
}
