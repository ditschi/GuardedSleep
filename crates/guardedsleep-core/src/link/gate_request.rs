//! Parent: the state of a request for its own gate (`parent-adjusts-sensitivity` D6). Pending
//! until a status carries every requested value, failed after `GATE_REQUEST_WINDOW_MS`, never
//! resent or queued; a newer request replaces it.

use super::LinkAction;
use super::event::{GateRequestState, LinkEvent, emit};
use super::gate_undo::GateValues;
use super::levels::round4;
use super::state::{GateRequest, Link};
use crate::protocol::DeviceStatus;

impl Link {
    pub(super) fn begin_gate_request(
        &mut self,
        threshold: Option<f64>,
        hold_ms: Option<u64>,
        prior: Option<GateValues>,
        out: &mut Vec<LinkAction>,
    ) {
        self.audio.gate_request = Some(GateRequest {
            // The baby reports `round4(threshold)` (`merged_status` in audio.rs), so compare that.
            threshold: threshold.map(round4),
            hold_ms,
            sent_at: self.now,
            prior,
            failed: false,
        });
        emit(out, state_event(GateRequestState::Pending));
    }

    /// The request could not be sent, or the run ended: whatever was pending is over and fails.
    pub(super) fn fail_gate_request(&mut self, out: &mut Vec<LinkAction>) {
        self.audio.gate_request = None;
        emit(out, state_event(GateRequestState::Failed));
    }

    /// The run ends: a request that is still pending fails once; a failed one only goes away.
    pub(super) fn end_gate_request(&mut self, out: &mut Vec<LinkAction>) {
        if self.audio.gate_request.as_ref().is_some_and(|r| !r.failed) {
            self.fail_gate_request(out);
        }
        self.audio.gate_request = None;
    }

    /// The window ran out without a matching status.
    pub(super) fn expire_gate_request(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        if let Some(r) = self.audio.gate_request.as_mut()
            && r.ran_out(now)
        {
            r.failed = true;
            emit(out, state_event(GateRequestState::Failed));
        }
    }

    /// A status with every requested value ends the request, also a failed one: the values are in
    /// effect. A status queued before the request was sent may confirm it too, which is harmless:
    /// the values hold either way. An absent value in the status is unknown and matches nothing.
    pub(super) fn confirm_gate_request(
        &mut self,
        status: &DeviceStatus,
        out: &mut Vec<LinkAction>,
    ) {
        let Some(r) = self.audio.gate_request.as_ref() else {
            return;
        };
        let set = GateValues::of(r.threshold, r.hold_ms);
        if set.matches(status) {
            let prior = r.prior.clone();
            self.audio.gate_request = None;
            if let Some(prior) = prior {
                self.offer_gate_undo(prior, set, out);
            }
            emit(out, state_event(GateRequestState::Applied));
        }
    }
}

fn state_event(state: GateRequestState) -> LinkEvent {
    LinkEvent::NoiseGateRequest { state }
}
