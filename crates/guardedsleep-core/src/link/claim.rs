//! The going-to-the-baby claim from both sides (`multi-parent-pairings`, parent-alerts
//! "Going-to-the-baby claim"). The claiming parent sends `noise_ack` and waits for the hub's
//! `noise_ack_result`; the other parent silences tone and vibration on `noise_acked_elsewhere` until
//! the claim ends. The hub's rules (forward, expiry, lapse) live in `crate::hub`.

use super::LinkAction;
use super::alert_sequence::AlertProgress;
use super::constants::CLAIM_RESULT_TIMEOUT_MS;
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::protocol::{DataMessage, NoiseEventRef, OtherParent};

/// A `noise_ack` of the parent that the hub has not taken yet: the event it names and whether
/// that is the baby's current event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ClaimAck {
    pub(crate) event: NoiseEventRef,
    pub(crate) current: bool,
}

/// A claim of this parent that waits for the hub's answer.
/// One `noise_alert` as the baby sent it: the level, whether it is a test and the event it names.
pub(super) struct AlertReport {
    pub(super) rms: f64,
    pub(super) probe: bool,
    pub(super) event: Option<NoiseEventRef>,
    pub(super) reopen: Option<bool>,
}

struct Pending {
    event: NoiseEventRef,
    event_id: u64,
    deadline: u64,
}

/// The parent's side of a claim.
#[derive(Default)]
pub(super) struct ClaimWatch {
    /// The baby's id of the running noise event, from its last `noise_alert`.
    peer_ref: Option<NoiseEventRef>,
    pending: Option<Pending>,
}

impl Link {
    /// The baby reports a second parent device and no claim is waiting for its answer.
    fn claim_offered(&self) -> bool {
        let other = self.watch.peer_status.as_ref().and_then(|s| s.other_parent);
        other == Some(OtherParent::Connected) && self.watch.claim.pending.is_none()
    }

    /// Parent: "I'm going to the baby". Offered only while the baby reports a second parent device
    /// and for a real running event; it acknowledges the event like a reaction.
    pub(super) fn on_claim_noise(&mut self, out: &mut Vec<LinkAction>) {
        if !self.claim_offered() {
            return;
        }
        let (Some(e), Some(event)) = (self.watch.event.as_mut(), self.watch.claim.peer_ref) else {
            return;
        };
        if e.is_test() {
            return;
        }
        e.acked = true;
        let event_id = e.id;
        if self.send_app(&DataMessage::NoiseAck { event }, out) {
            let deadline = self.now.saturating_add(CLAIM_RESULT_TIMEOUT_MS);
            self.watch.claim.pending = Some(Pending {
                event,
                event_id,
                deadline,
            });
        } else {
            emit(
                out,
                LinkEvent::NoiseClaimResult {
                    event_id,
                    delivered: false,
                    nobody_else: false,
                },
            );
        }
    }

    /// Parent: the baby named its noise event. A different one than before ends a silence.
    pub(super) fn note_peer_event_ref(
        &mut self,
        event: Option<NoiseEventRef>,
        out: &mut Vec<LinkAction>,
    ) {
        let Some(event) = event else {
            return;
        };
        if self.watch.claim.peer_ref.replace(event) != Some(event) {
            self.end_silence(out);
        }
    }

    /// Whether a marked re-report names the latest full alarm's event, which still runs here. A
    /// marker with any other number is a new sound and handled as a normal alert.
    pub(super) fn is_known_re_report(&self, report: &AlertReport) -> bool {
        !report.probe
            && report.reopen == Some(true)
            && report.event.is_some()
            && report.event == self.watch.claim.peer_ref
            && self
                .watch
                .event
                .as_ref()
                .is_some_and(|e| !e.is_test() && !e.expired(self.now))
    }

    /// Parent: the hub's word on a claim.
    pub(super) fn on_hub_claim_message(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        match msg {
            DataMessage::NoiseAckResult {
                event,
                delivered,
                nobody_else,
            } => {
                let pending = self.watch.claim.pending.take_if(|p| p.event == event);
                if let Some(p) = pending {
                    let event_id = p.event_id;
                    emit(
                        out,
                        LinkEvent::NoiseClaimResult {
                            event_id,
                            delivered,
                            nobody_else,
                        },
                    );
                }
            }
            DataMessage::NoiseAckedElsewhere { event, since } => {
                self.on_claimed_elsewhere(event, since, out)
            }
            DataMessage::NoiseClaimEnded { event } if self.watch.claim.peer_ref == Some(event) => {
                if let Some(event_id) = self.end_silence(out) {
                    emit(out, LinkEvent::NoiseClaimEnded { event_id });
                }
            }
            _ => {}
        }
    }

    /// The claim of another parent covers this phone's running real event only.
    fn on_claimed_elsewhere(
        &mut self,
        event: NoiseEventRef,
        since: u64,
        out: &mut Vec<LinkAction>,
    ) {
        if self.watch.claim.peer_ref != Some(event) {
            return;
        }
        let Some(e) = self.watch.event.as_mut().filter(|e| !e.is_test()) else {
            return;
        };
        e.alert.silence();
        let event_id = e.id;
        emit(
            out,
            LinkEvent::NoiseClaimedElsewhere {
                event_id,
                since_ms: since,
            },
        );
    }

    /// Lets the alert resume; returns the event's id if it was silenced.
    fn end_silence(&mut self, out: &mut Vec<LinkAction>) -> Option<u64> {
        let e = self.watch.event.as_mut()?;
        let silenced = AlertProgress::resume(&mut e.alert);
        let id = e.id;
        if silenced {
            self.alert_housekeeping(out);
        }
        silenced.then_some(id)
    }

    /// A claim that waits for the hub's answer, as if `ClaimNoise` had been sent on a live link.
    #[cfg(test)]
    pub(super) fn pending_claim_for_test(
        &mut self,
        event: NoiseEventRef,
        event_id: u64,
        deadline: u64,
    ) {
        self.watch.claim.pending = Some(Pending {
            event,
            event_id,
            deadline,
        });
    }

    /// Parent: this phone's own link was lost. The hub can no longer tell it when the claim ends,
    /// so the alert resumes now rather than stay silent until a link that may never come back.
    pub(super) fn on_own_link_lost(&mut self, out: &mut Vec<LinkAction>) {
        if let Some(event_id) = self.end_silence(out) {
            emit(out, LinkEvent::NoiseClaimEnded { event_id });
        }
    }

    /// Parent: a claim the hub did not answer in time was not delivered.
    pub(super) fn claim_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        if let Some(p) = self.watch.claim.pending.take_if(|p| now >= p.deadline) {
            let event_id = p.event_id;
            emit(
                out,
                LinkEvent::NoiseClaimResult {
                    event_id,
                    delivered: false,
                    nobody_else: false,
                },
            );
        }
    }

    /// Baby hub member: the parent claims `event`; the hub takes it from here.
    pub(super) fn on_peer_noise_ack(&mut self, event: NoiseEventRef) {
        if self.audio.event_nonce.is_some() {
            let current = self.audio.event == Some(event);
            self.audio.claim_ack = Some(ClaimAck { event, current });
        }
    }

    /// Hub: the claim this link received, once.
    pub(crate) fn take_noise_ack(&mut self) -> Option<ClaimAck> {
        self.audio.claim_ack.take()
    }

    /// Hub: the id of the noise event that started last.
    pub(crate) fn current_event(&self) -> Option<NoiseEventRef> {
        self.audio.event
    }

    /// Hub: whether this link's own rules want its audio open right now.
    pub(crate) fn mic_wanted(&self) -> bool {
        self.audio.mic_enabled
    }

    /// Hub: a trusted, open connection to the parent.
    ///
    /// A baby counts the parent only after its proof or first pin passed on this attempt: an
    /// attempt that is verified at the DTLS level holds no place yet (`baby-hub-five-parents`).
    pub(crate) fn peer_open(&self) -> bool {
        self.live_verified() && self.parent_proven()
    }

    /// Hub: the actions that send `msg` to the parent, none if no trusted connection is open.
    pub(crate) fn message_to_parent(&self, msg: &DataMessage) -> Vec<LinkAction> {
        let mut out = Vec::new();
        if self.live_verified() {
            self.send_app(msg, &mut out);
        }
        out
    }
}
