//! The live attempt: creating and closing it, what its events mean for the link and what an
//! ended or refused one costs (ADR-017 §2-§7). There is never more than one live attempt, and
//! `close_attempt` always comes before the `create_attempt` that replaces it.

use super::LinkAction;
use super::constants::{CLOSED_ATTEMPTS_REMEMBERED, FIRST_PAIRING_MISMATCHES};
use super::event::{LinkEvent, emit};
use super::message_keys::HINT_RECOVERY;
use super::state::{ClosedAttempt, Link, Live, Mode, Phase};
use crate::attempt::{Attempt, AttemptConfig, AttemptEvent, DEFAULT_ATTEMPT_TIMEOUT_MS};
use crate::protocol::{Role, SignalPayload};
use crate::time::DurationMs;

/// The ids that tie an attempt to a request: its own and, once the peer's request or offer is
/// known, the peer's.
pub(super) struct AttemptIds {
    pub(super) own: String,
    pub(super) remote: Option<String>,
}

impl Link {
    /// The live attempt `handle`, unless it ended: late callbacks of a closed attempt find none.
    pub(super) fn live_mut(&mut self, handle: u32) -> Option<&mut Live> {
        self.flow
            .live
            .as_mut()
            .filter(|l| l.attempt.handle() == handle && !l.attempt.is_finished())
    }

    /// Handle of the live attempt, if any (for tests and diagnostics).
    pub fn live_attempt(&self) -> Option<u32> {
        self.flow.live.as_ref().map(|l| l.attempt.handle())
    }

    pub(super) fn live_handle(&self) -> Option<u32> {
        self.flow.live.as_ref().map(|l| l.attempt.handle())
    }

    /// An attempt exists and has not ended.
    pub(super) fn has_unfinished_attempt(&self) -> bool {
        self.flow
            .live
            .as_ref()
            .is_some_and(|l| !l.attempt.is_finished())
    }

    /// The live attempt verified and, on a baby that pinned a parent, the parent proof passed too.
    pub(super) fn live_verified(&self) -> bool {
        self.flow
            .live
            .as_ref()
            .is_some_and(|l| self.trusted(l) && !l.attempt.is_finished())
    }

    /// `l` is verified at the DTLS level and not waiting for a parent proof.
    pub(super) fn trusted(&self, l: &Live) -> bool {
        l.attempt.is_verified() && self.trust.proof_due.is_none()
    }

    /// A reachability check is running (mailboxes are held closed otherwise).
    pub(super) fn probing(&self) -> bool {
        self.probe.running.is_some() && self.live_verified()
    }

    /// A fresh attempt id for a request or an offer.
    pub(super) fn fresh_aid(&mut self) -> String {
        format!("{:016x}{:016x}", self.rng.next(), self.rng.next())
    }

    pub(super) fn create_attempt(
        &mut self,
        ids: AttemptIds,
        offerer: bool,
        out: &mut Vec<LinkAction>,
    ) {
        // Close-before-create; there is never more than one live attempt.
        self.close_live(out);
        self.ice.batches = 0;
        self.ice.last_flush = None;
        let handle = self.flow.next_handle;
        self.flow.next_handle = self.flow.next_handle.wrapping_add(1).max(1);
        let attempt = Attempt::new(
            AttemptConfig {
                role: self.cfg.role,
                psk: Some(self.psk.clone()),
                room: self.room.clone(),
                handle,
                own_aid: ids.own,
                reply_to: if offerer { ids.remote.clone() } else { None },
                remote_aid: ids.remote,
                heartbeat_interval: DurationMs::new(self.cfg.heartbeat_interval_ms),
                liveness: DurationMs::new(self.liveness_ms),
                attempt_timeout: DurationMs::new(DEFAULT_ATTEMPT_TIMEOUT_MS),
                check_audio_directions: true,
                require_dtls_fingerprint: self.cfg.require_dtls_fingerprint,
            },
            self.clock(),
        );
        out.push(LinkAction::CreateAttempt {
            attempt: handle,
            offerer,
            ice_servers: self.ice_servers(),
        });
        if offerer {
            out.push(LinkAction::CreateOffer { attempt: handle });
        }
        // The gate control is told again on every attempt: a restarted model starts empty.
        self.watch.gate_control = None;
        self.flow.live = Some(Live { attempt });
    }

    fn remember_closed(&mut self, l: &Live) {
        let offer = (self.cfg.role == Role::Parent)
            .then(|| l.attempt.remote_aid().map(str::to_owned))
            .flatten();
        let closed = &mut self.flow.closed;
        if closed.len() == CLOSED_ATTEMPTS_REMEMBERED {
            closed.pop_front();
        }
        closed.push_back(ClosedAttempt {
            own: l.attempt.own_aid().to_owned(),
            offer,
        });
    }

    /// `aid` belongs to a closed attempt. Only ever a reason to drop a frame.
    pub(super) fn is_closed_aid(&self, aid: &str) -> bool {
        self.flow
            .closed
            .iter()
            .any(|c| c.own == aid || c.offer.as_deref() == Some(aid))
    }

    pub(super) fn close_live(&mut self, out: &mut Vec<LinkAction>) {
        // Talk-back first: the speaker stops and the microphone closes on every path that drops
        // the live attempt (loss, mismatch, stop, release, re-pair, the close before a create).
        self.teardown_talk(out);
        self.trust.proof_due = None;
        // However a refused attempt ends (linger over, the parent hung up, a stop), the refusal is
        // over; the hub releases the link if it still runs.
        if matches!(self.trust.phase, Phase::Refusing { .. }) {
            self.trust.phase = Phase::Open;
            self.trust.refusal_over = true;
        }
        self.env.resend = None;
        self.ice.buf = None;
        if let Some(l) = self.flow.live.take() {
            self.remember_closed(&l);
            out.push(LinkAction::CloseAttempt {
                attempt: l.attempt.handle(),
            });
        }
    }

    /// What the live attempt reported: signaling to send, data to send, and the verdicts.
    pub(super) fn process(&mut self, events: Vec<AttemptEvent>, out: &mut Vec<LinkAction>) {
        for event in events {
            if self.mode != Mode::Running {
                return;
            }
            let Some(handle) = self.live_handle() else {
                return;
            };
            match event {
                AttemptEvent::Signal(payload) => self.on_attempt_signal(payload, out),
                AttemptEvent::SendData(text) => out.push(LinkAction::SendData {
                    attempt: handle,
                    text,
                }),
                AttemptEvent::Message(msg) => self.on_peer_message(msg, out),
                verdict @ (AttemptEvent::Verified
                | AttemptEvent::Mismatch
                | AttemptEvent::DtlsMismatch
                | AttemptEvent::LivenessLost
                | AttemptEvent::Failed(_)) => self.on_attempt_verdict(verdict, out),
            }
        }
    }

    /// Local candidates are batched; everything else goes out at once.
    fn on_attempt_signal(&mut self, payload: SignalPayload, out: &mut Vec<LinkAction>) {
        match payload {
            SignalPayload::Ice { aid, candidate } => self.buffer_ice(aid, candidate),
            other => self.send_payload(&other, out),
        }
    }

    fn on_attempt_verdict(&mut self, verdict: AttemptEvent, out: &mut Vec<LinkAction>) {
        match verdict {
            AttemptEvent::Verified => self.on_verified(out),
            AttemptEvent::Mismatch => self.on_mismatch("pair_proof_mismatch", out),
            AttemptEvent::DtlsMismatch => self.on_mismatch("dtls_fingerprint_mismatch", out),
            AttemptEvent::LivenessLost => self.on_attempt_ended("liveness_lost", out),
            AttemptEvent::Failed(reason) => self.on_attempt_ended(&reason, out),
            // Routed by `process`, which never hands them over.
            AttemptEvent::Signal(_) | AttemptEvent::SendData(_) | AttemptEvent::Message(_) => {}
        }
    }

    fn on_attempt_ended(&mut self, reason: &str, out: &mut Vec<LinkAction>) {
        let Some(live) = self.flow.live.as_ref() else {
            return;
        };
        let was_verified = self.trusted(live);
        // A DTLS-verified attempt that never proved its parent is neither a recovery nor a media
        // failure: it only backs off.
        let untrusted_verified = live.attempt.is_verified() && !was_verified;
        let exchanged = live.attempt.sdp_exchanged() && !untrusted_verified;
        let last_alive = live.attempt.last_alive().as_millis();
        self.close_live(out);
        self.end_gate_undo(out);
        emit(
            out,
            LinkEvent::Failed {
                reason: reason.to_owned(),
            },
        );
        if was_verified {
            self.on_verified_attempt_lost(last_alive, out);
            return;
        }
        if exchanged {
            self.outage.media_failures += 1;
        }
        self.try_failed();
    }

    pub(super) fn on_verified_attempt_lost(&mut self, last_alive: u64, out: &mut Vec<LinkAction>) {
        // The mailboxes were closed while the attempt was verified; the housekeeping reopens them
        // now (every one at once: the peer's new session has to be heard).
        self.probe.running = None;
        self.child_state_link_lost(out);
        self.set_hint(HINT_RECOVERY, false, out);
        self.outage.last_alive = Some(last_alive);
        if self.outage.start.is_none() {
            self.outage.start = Some(last_alive);
            self.audio.outage_max_gap = 0;
        }
        // The intent died with the attempt; the parent re-sends it after a short outage.
        if self.audio.parent_listen {
            self.audio.parent_listen = false;
            if self.cfg.role == Role::Baby {
                emit(out, LinkEvent::ListenChanged { enabled: false });
            }
        }
        self.apply_mic(out);
        self.audio.last_sent_status = None;
        self.immediate_retry();
    }

    /// A peer that proved the wrong key, or whose DTLS certificate differs from its SDP.
    fn on_mismatch(&mut self, reason: &str, out: &mut Vec<LinkAction>) {
        self.outage.mismatches += 1;
        self.close_live(out);
        emit(
            out,
            LinkEvent::Failed {
                reason: reason.into(),
            },
        );
        if self.outage.ever_verified {
            emit(
                out,
                LinkEvent::SecurityWarning {
                    key: "wrong_key_attempt".into(),
                },
            );
            self.hold_after_refusal();
        } else if self.outage.mismatches >= FIRST_PAIRING_MISMATCHES {
            self.terminal("pairing_key_mismatch", out);
        } else {
            self.try_failed();
        }
    }
}
