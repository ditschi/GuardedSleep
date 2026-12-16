//! The link side of the hub's single noise gate (`multi-parent-pairings`, "Shared noise gate and
//! event ids"): the link does the rest of the sample handling, hands the sample to the hub and
//! mirrors what the hub's gate decided.

use super::LinkAction;
use super::state::Link;
use crate::noise::{GateChange, GateParams};
use crate::protocol::NoiseEventRef;

/// What the hub's gate made of one sample (or what a joining link must know of it).
#[derive(Debug, Clone, Copy)]
pub(crate) struct GateOutcome {
    pub(crate) rms: f64,
    pub(crate) loud: bool,
    /// The change to loud or quiet this sample made, if any.
    pub(crate) change: Option<GateChange>,
    /// The id of the open or latest noise event of the run.
    pub(crate) event: Option<NoiseEventRef>,
}

impl Link {
    /// The gate settings in effect (the hub's gate follows them).
    pub(crate) fn gate_params(&self) -> GateParams {
        self.audio.gate.params()
    }

    /// Hub: a link that joins takes the baby's current default as its gate (a link built from an
    /// invite carries the factory values).
    pub(crate) fn adopt_gate(&mut self, params: GateParams) {
        self.audio.gate.set_params(params);
    }

    /// Hub: the gate settings a parent set over this link, once.
    pub(crate) fn take_own_gate_change(&mut self) -> Option<GateParams> {
        self.audio.own_gate_change.take()
    }

    /// Hub: the level sample the link did not gate itself, once.
    pub(crate) fn take_gate_sample(&mut self) -> Option<f64> {
        self.audio.gate_sample.take()
    }

    /// Hub: a talk ended, so the gate restarts its hold time, once.
    pub(crate) fn take_gate_restart(&mut self) -> bool {
        std::mem::take(&mut self.audio.gate_restart)
    }

    /// A short re-report: the marked alert for the event of the latest full alarm. It starts no
    /// missed-events entry on a trusted link; one that is not counts as a missed sound.
    fn send_re_report(&mut self, rms: f64, out: &mut Vec<LinkAction>) {
        if !self.send_alert_message(rms, true, out) {
            self.log_alert(rms);
        }
    }

    /// Whether an alert sent now reaches the parent (a live attempt whose parent is proven).
    pub(crate) fn reaches_parent(&self) -> bool {
        self.flow.live.as_ref().is_some_and(|l| self.trusted(l))
    }

    /// The hub's gate decided: the link takes its state and event id, opens the microphone path
    /// for a loud room and tells its parent about a new event. A link that starts mid-noise gets
    /// the open event this way, with no change.
    pub(crate) fn apply_hub_gate(&mut self, o: GateOutcome) -> Vec<LinkAction> {
        let mut out = Vec::new();
        self.audio.gate.mirror(o.loud, o.rms);
        self.audio.event = o.event;
        if let Some(GateChange::Loud { rms }) = o.change {
            self.log_alert(rms);
        }
        if self.audio.noise_streaming != o.loud {
            self.audio.noise_streaming = o.loud;
            // The audio tail follows the shared gate like the path itself.
            if o.loud {
                self.audio.tail.gate_loud(self.clock());
            } else {
                self.audio.tail.gate_quiet(self.clock());
            }
            self.apply_mic(&mut out);
        }
        match o.change {
            Some(GateChange::Loud { rms }) => self.send_noise_alert(rms, &mut out),
            Some(GateChange::ReReport { rms }) => self.send_re_report(rms, &mut out),
            _ => {}
        }
        out
    }
}
