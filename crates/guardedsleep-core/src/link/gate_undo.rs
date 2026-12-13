//! Parent: the one-step undo of its last applied change of its own gate (`parent-adjusts-sensitivity`
//! D10). The core keeps the values before the change (memory only), offers "Undo" while the
//! baby's status equals what this parent set, for `GATE_UNDO_WINDOW_MS` after the change was
//! applied, and ends it on a differing status (a reset of the baby too), a lost link or the end of
//! the run. Undo itself is an ordinary request, rate limit included.

// aihealth: disable=primitive_obsession -- the undo state holds optional gate values and a clock reading in ms, like the gate request beside it
use super::LinkAction;
use super::constants::GATE_UNDO_WINDOW_MS;
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::protocol::DeviceStatus;

/// The two values of a gate as the baby reports them; a field a request did not carry is absent.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct GateValues {
    threshold: Option<f64>,
    hold_ms: Option<u64>,
}

impl GateValues {
    pub(super) fn of(threshold: Option<f64>, hold_ms: Option<u64>) -> Self {
        GateValues { threshold, hold_ms }
    }

    /// The status carries every value this has; an absent value in the status matches nothing.
    pub(super) fn matches(&self, status: &DeviceStatus) -> bool {
        self.threshold
            .is_none_or(|t| status.noise_threshold == Some(t))
            && self.hold_ms.is_none_or(|h| status.noise_hold_ms == Some(h))
    }
}

/// What "Undo" restores, what this parent set and since when it holds.
pub(super) struct GateUndo {
    prior: GateValues,
    set: GateValues,
    applied_at: u64,
}

impl Link {
    /// The baby's values for the fields a request carries, as its last status reported them;
    /// none when it has not said so, which leaves the change without an undo.
    pub(super) fn gate_values_before(
        &self,
        threshold: Option<f64>,
        hold_ms: Option<u64>,
    ) -> Option<GateValues> {
        let status = self.watch.peer_status.as_ref()?;
        let before_threshold = match threshold {
            Some(_) => Some(status.noise_threshold?),
            None => None,
        };
        let before_hold = match hold_ms {
            Some(_) => Some(status.noise_hold_ms?),
            None => None,
        };
        Some(GateValues::of(before_threshold, before_hold))
    }

    /// The change was applied: offer its undo.
    pub(super) fn offer_gate_undo(
        &mut self,
        prior: GateValues,
        set: GateValues,
        out: &mut Vec<LinkAction>,
    ) {
        let was_offered = self.audio.gate_undo.is_some();
        self.audio.gate_undo = Some(GateUndo {
            prior,
            set,
            applied_at: self.now,
        });
        if !was_offered {
            emit(out, undo_event(true));
        }
    }

    /// "Undo": the previous values go out as an ordinary request, which earns no undo of its own.
    pub(super) fn on_undo_noise_gate(&mut self, out: &mut Vec<LinkAction>) {
        self.expire_gate_undo(out);
        let Some(undo) = self.audio.gate_undo.as_ref() else {
            return;
        };
        let (threshold, hold_ms) = (undo.prior.threshold, undo.prior.hold_ms);
        self.send_gate_request(threshold, hold_ms, None, out);
    }

    /// A status that differs from what this parent set ends the undo.
    pub(super) fn check_gate_undo(&mut self, status: &DeviceStatus, out: &mut Vec<LinkAction>) {
        if self
            .audio
            .gate_undo
            .as_ref()
            .is_some_and(|u| !u.set.matches(status))
        {
            self.end_gate_undo(out);
        }
    }

    /// Ten minutes after the change was applied the undo is gone.
    pub(super) fn expire_gate_undo(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        if self
            .audio
            .gate_undo
            .as_ref()
            .is_some_and(|u| now.saturating_sub(u.applied_at) >= GATE_UNDO_WINDOW_MS)
        {
            self.end_gate_undo(out);
        }
    }

    /// The undo is over, whatever the reason; said once.
    pub(super) fn end_gate_undo(&mut self, out: &mut Vec<LinkAction>) {
        if self.audio.gate_undo.take().is_some() {
            emit(out, undo_event(false));
        }
    }
}

fn undo_event(available: bool) -> LinkEvent {
    LinkEvent::NoiseGateUndo { available }
}
