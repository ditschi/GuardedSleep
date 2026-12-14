//! Parent: the one-step undo of its last applied change of its own gate (`parent-adjusts-sensitivity`
//! D10). The core keeps the values before the change (memory only), offers "Undo" while the
//! baby's status equals what this parent set, for `GATE_UNDO_WINDOW_MS` after the change was
//! applied, and ends it on a differing status (a reset of the baby too), a lost link or the end of
//! the run. Undo itself is an ordinary request, rate limit included.

use super::LinkAction;
use super::constants::GATE_UNDO_WINDOW_MS;
use super::event::{LinkEvent, emit};
use super::levels::round4;
use super::state::Link;
use crate::noise::{GateFields, validate_gate_params};
use crate::protocol::DeviceStatus;

/// The two values of a gate as the baby reports them; a field a request did not carry is absent.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct GateValues {
    pub(super) threshold: Option<f64>,
    pub(super) hold_ms: Option<u64>,
    pub(super) window_ms: Option<u64>,
}

impl GateValues {
    /// The values of a request that is in range and not empty (`validate_gate_params`).
    pub(super) fn validated(fields: GateFields) -> Option<Self> {
        let f = validate_gate_params(fields.threshold, fields.hold_ms, fields.window_ms)?;
        Some(GateValues {
            threshold: f.threshold,
            hold_ms: f.hold_ms,
            window_ms: f.window_ms,
        })
    }

    /// The values as the baby reports them: it rounds the threshold to four places.
    pub(super) fn as_reported(&self) -> Self {
        GateValues {
            threshold: self.threshold.map(round4),
            hold_ms: self.hold_ms,
            window_ms: self.window_ms,
        }
    }

    /// The status carries every value this has; an absent value in the status matches nothing.
    pub(super) fn matches(&self, status: &DeviceStatus) -> bool {
        self.threshold
            .is_none_or(|t| status.noise_threshold == Some(t))
            && self.hold_ms.is_none_or(|h| status.noise_hold_ms == Some(h))
            && self
                .window_ms
                .is_none_or(|w| status.noise_window_ms == Some(w))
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
    pub(super) fn gate_values_before(&self, set: &GateValues) -> Option<GateValues> {
        let status = self.watch.peer_status.as_ref()?;
        let before_threshold = match set.threshold {
            Some(_) => Some(status.noise_threshold?),
            None => None,
        };
        let before_hold = match set.hold_ms {
            Some(_) => Some(status.noise_hold_ms?),
            None => None,
        };
        let before_window = match set.window_ms {
            Some(_) => Some(status.noise_window_ms?),
            None => None,
        };
        Some(GateValues {
            threshold: before_threshold,
            hold_ms: before_hold,
            window_ms: before_window,
        })
    }

    /// The change was applied: offer its undo, unless it changed nothing.
    pub(super) fn offer_gate_undo(
        &mut self,
        prior: GateValues,
        set: GateValues,
        out: &mut Vec<LinkAction>,
    ) {
        if prior == set {
            return;
        }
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
        // The baby's own values, but a status is untrusted: they go out only inside the range.
        let Some(prior) = GateValues::validated(GateFields {
            threshold: undo.prior.threshold,
            hold_ms: undo.prior.hold_ms,
            window_ms: undo.prior.window_ms,
        }) else {
            return;
        };
        self.send_gate_request(prior, None, out);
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
