//! The noise gate of one link (`parent-adjusts-sensitivity`, design D7). Every link has its own, and
//! all of them listen to the hub's shared microphone samples. A gate numbers its events with the
//! nonce of this start plus its own counter, and its outcome goes only to its own link, so parents
//! with different settings alert separately. Gates with equal settings number their events
//! alike, because each counter starts at zero under the same nonce.

use super::grace::At;
use crate::link::GateOutcome;
use crate::noise::{GateChange, GateParams, NoiseGate};
use crate::protocol::NoiseEventRef;
use crate::time::MonoMs;

pub(super) struct LinkGate {
    gate: NoiseGate,
    nonce: u32,
    seq: u32,
    event: Option<NoiseEventRef>,
}

impl LinkGate {
    pub(super) fn new(params: GateParams) -> Self {
        Self {
            gate: NoiseGate::new(params).with_rereport(),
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

    pub(super) fn params(&self) -> GateParams {
        self.gate.params()
    }

    #[cfg(test)]
    pub(super) fn params_for_test(&self) -> GateParams {
        self.gate.params()
    }

    #[cfg(test)]
    pub(super) fn window_for_test(&self) -> crate::time::DurationMs {
        self.gate.window_for_test()
    }

    pub(super) fn restart_hold(&mut self, now: At) {
        self.gate.restart_hold(MonoMs::new(now.0));
    }

    /// Whether this link's gate is open now: it saw a loud sound and has not yet seen the quiet
    /// that closes it. `event` then names the event that opened it.
    pub(super) fn is_loud(&self) -> bool {
        self.gate.is_loud()
    }

    pub(super) fn event(&self) -> Option<NoiseEventRef> {
        self.event
    }

    /// One sample through the gate; a change to loud opens the next event.
    pub(super) fn sample(&mut self, now: At, rms: f64) -> GateOutcome {
        let change = self.gate.sample(MonoMs::new(now.0), rms);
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

impl super::BabyHub {
    /// A full alarm starts a missed-events entry for the link; a re-report starts none for a
    /// parent that gets it, and counts as a missed sound for one that does not.
    pub(super) fn log_gate_change(&mut self, n: u8, outcome: &GateOutcome, now: At) {
        let rms = match outcome.change {
            Some(GateChange::Loud { rms }) => rms,
            Some(GateChange::ReReport { rms })
                if !self
                    .link(super::LinkId(n))
                    .is_some_and(crate::link::Link::reaches_parent) =>
            {
                rms
            }
            _ => return,
        };
        self.alerts.note(n, outcome.event, Some((now.0, rms)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::DurationMs;

    fn params() -> GateParams {
        GateParams {
            threshold: 0.5,
            hold: DurationMs::new(1_000),
            window: crate::noise::DEFAULT_WINDOW,
        }
    }

    /// A gate that heard 1.5 s of loud sound, the last sample at 1.5 s.
    fn loud_gate() -> LinkGate {
        let mut gate = LinkGate::new(params());
        for i in 0..=15 {
            gate.sample(At(i * 100), 0.9);
        }
        gate
    }

    #[test]
    fn a_new_gate_is_quiet_and_a_held_loud_sound_opens_it() {
        assert!(!LinkGate::new(params()).is_loud());
        assert!(loud_gate().is_loud());
    }

    #[test]
    fn a_restarted_hold_time_keeps_a_loud_gate_open_for_the_release_time() {
        let mut gate = loud_gate();
        gate.restart_hold(At(3_000));
        assert!(gate.sample(At(3_600), 0.0).change.is_none());
        assert!(gate.is_loud());
        let released = gate.sample(At(5_100), 0.0);
        assert!(matches!(released.change, Some(GateChange::Quiet)));
    }
}
