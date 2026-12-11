//! A verified attempt becomes a link: the DTLS verification, the proofs of a pinned pairing and
//! what the link does once the attempt is trusted (ADR-017 §2, `pairing`).

use super::LinkAction;
use super::constants::{LISTEN_RESUME_MS, PARENT_PROOF_WAIT_MS};
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::protocol::{DataMessage, Role};

/// What the link just recovered from, for the steps that follow a trusted attempt.
pub(super) struct Recovery {
    /// The first trusted attempt of this run.
    pub(super) first: bool,
    /// When the outage began; `None` outside one.
    pub(super) outage_start: Option<u64>,
    pub(super) down_ms: u64,
}

impl Recovery {
    /// The parent's listen intent survives the outage: it was short, or there was none.
    fn keeps_listening(&self) -> bool {
        if self.first || self.outage_start.is_none() {
            return true;
        }
        self.down_ms < LISTEN_RESUME_MS
    }
}

impl Link {
    /// The attempt verified at the DTLS level. A baby that pinned a parent keeps the attempt
    /// untrusted until the parent proves the secret (no microphone path, no status, nothing that
    /// counts as recovery); everything else is trusted at once.
    pub(super) fn on_verified(&mut self, out: &mut Vec<LinkAction>) {
        // A first pairing draws its secret now: the parent is no link until the baby pinned it.
        if self.cfg.role == Role::Parent && self.trust.pin.is_none() {
            self.draw_parent_secret();
        }
        if !self.awaits_proof() {
            return self.on_trusted(out);
        }
        if self.baby_needs_new_code() {
            self.trust.pair_again = true;
        }
        self.trust.proof_due = Some(self.now.saturating_add(PARENT_PROOF_WAIT_MS));
        if self.cfg.role == Role::Parent {
            self.send_parent_credentials(out);
        }
    }

    /// A pinned pairing proves the secret in both directions before either side trusts the
    /// attempt: the baby waits for the parent proof, the parent for the baby proof. A parent whose
    /// secret the baby has not acknowledged yet is still in the first pairing: it waits for the
    /// `pin_ack` (or a `places_full`) and shows no connection before.
    fn awaits_proof(&self) -> bool {
        match self.cfg.role {
            // An unpinned baby inside the first-pairing window waits for the parent's pin and
            // answers it before it sends anything; outside the window it waits for a proof it
            // cannot check and refuses like a missing parent proof.
            Role::Baby => true,
            Role::Parent => self.trust.pin.is_some(),
        }
    }

    /// The attempt is verified and, where a pin exists, the parent proved it: this is a link.
    pub(super) fn on_trusted(&mut self, out: &mut Vec<LinkAction>) {
        // From here on no internet mailbox is open (design section 1): they would only give relays
        // an all-night connection pattern. Loss and `peer_stopped` reopen them.
        self.hold_mailboxes(out);
        let first = !self.outage.verified_in_run;
        let outage_start = self.record_trust();
        let down_ms = outage_start.map_or(0, |s| self.now.saturating_sub(s));
        if outage_start.is_some() && self.outage.max_level >= 1 {
            emit(out, LinkEvent::LinkRestored { down_ms });
        }
        self.reset_outage();
        self.reset_quality(out);
        if self.cfg.role == Role::Parent {
            // The flag goes to the platform before the state shows connected (design section 3).
            if first && !self.cfg.connected_since_start {
                out.push(LinkAction::PersistConnected);
            }
            self.outage.chime_due = true;
        }
        let recovery = Recovery {
            first,
            outage_start,
            down_ms,
        };
        match self.cfg.role {
            Role::Baby => self.baby_trusted(&recovery, out),
            Role::Parent => self.parent_trusted(&recovery, out),
        }
    }

    /// Notes the success and returns when the outage it ends began.
    fn record_trust(&mut self) -> Option<u64> {
        self.trust.pair_again = false;
        self.trust.pin_mismatch = false;
        self.trust.baby_unrecognised = false;
        self.outage.ever_verified = true;
        self.outage.verified_in_run = true;
        self.outage.mismatches = 0;
        self.flow.fail_count = 0;
        self.flow.hold_until = 0;
        self.outage.media_failures = 0;
        self.outage.last_success_at = self.now;
        self.outage.start.take()
    }

    /// The outage is over: levels, acknowledgement and the stop notice start afresh.
    fn reset_outage(&mut self) {
        self.outage.max_level = 0;
        self.outage.lost_emitted = false;
        self.outage.ack_until = None;
        self.outage.peer_stopped = false;
        self.outage.stop_pending_absence = false;
        self.outage.last_alive = Some(self.now);
    }

    fn baby_trusted(&mut self, recovery: &Recovery, out: &mut Vec<LinkAction>) {
        self.send_missed_events(recovery, out);
        // The gate reports only the quiet-to-loud change, and `send_app` drops it while no attempt
        // is trusted. Noise that is still going on when the link comes up (or comes back) would
        // otherwise never reach the parent, so announce it again.
        if self.audio.gate.is_loud() {
            self.send_noise_alert(self.audio.gate.last_rms(), out);
        }
        self.audio.last_sent_status = None;
        self.flush_status(out);
        self.send_mailbox_update(out);
    }

    pub(super) fn parent_trusted(&mut self, recovery: &Recovery, out: &mut Vec<LinkAction>) {
        // A pinned parent sent its proof when the attempt verified.
        if self.trust.pin.is_none() || self.parent_unacked() {
            self.send_parent_credentials(out);
        }
        if !self.watch.listen_intent {
            return;
        }
        if recovery.keeps_listening() {
            self.send_app(&DataMessage::Listen { enabled: true }, out);
        } else if self.talk.after_listen_running() {
            // The same end as an expiry: the cover of the noise event must not outlive the listen.
            self.end_after_listen(out);
        } else {
            self.watch.listen_intent = false;
            emit(out, LinkEvent::ListenChanged { enabled: false });
        }
    }
}
