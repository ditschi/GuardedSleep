//! The hub's single noise gate (`multi-parent-pairings`, "Shared noise gate and event ids"): one
//! gate runs on the shared microphone samples, numbers every event with the nonce of this start
//! plus a counter, and its outcome goes to every running link, so all parents see one event with
//! one id, and a link that starts mid-noise joins the open event.

use crate::link::GateOutcome;
use crate::noise::{GateChange, GateParams, NoiseGate};
use crate::protocol::NoiseEventRef;
use crate::time::MonoMs;

pub(super) struct HubGate {
    gate: NoiseGate,
    nonce: u32,
    seq: u32,
    event: Option<NoiseEventRef>,
}

impl HubGate {
    pub(super) fn new(params: GateParams) -> Self {
        Self {
            gate: NoiseGate::new(params),
            nonce: 0,
            seq: 0,
            event: None,
        }
    }

    /// A start of the hub: a fresh gate with this run's nonce and the counter from zero.
    pub(super) fn restart(&mut self, nonce: u32) {
        *self = Self::new(self.gate.params());
        self.nonce = nonce;
    }

    pub(super) fn set_params(&mut self, params: GateParams) {
        self.gate.set_params(params);
    }

    #[cfg(test)]
    pub(super) fn params_for_test(&self) -> GateParams {
        self.gate.params()
    }

    pub(super) fn restart_hold(&mut self, now: u64) {
        self.gate.restart_hold(MonoMs::new(now));
    }

    pub(super) fn event(&self) -> Option<NoiseEventRef> {
        self.event
    }

    /// One sample through the gate; a change to loud opens the next event.
    pub(super) fn sample(&mut self, now: u64, rms: f64) -> GateOutcome {
        let change = self.gate.sample(MonoMs::new(now), rms);
        if matches!(change, Some(GateChange::Loud { .. })) {
            self.seq = self.seq.wrapping_add(1);
            self.event = Some(NoiseEventRef {
                nonce: self.nonce,
                seq: self.seq,
            });
        }
        GateOutcome {
            rms: self.gate.last_rms(),
            loud: self.gate.is_loud(),
            change,
            event: self.event,
        }
    }

    /// The state a starting link joins.
    pub(super) fn state(&self) -> GateOutcome {
        GateOutcome {
            rms: self.gate.last_rms(),
            loud: self.gate.is_loud(),
            change: None,
            event: self.event,
        }
    }
}
