//! A read-only second view of the gate for the dev-build sound classifier.
//!
//! The observer runs its own [`NoiseGate`] on the same samples, settings and pauses as the real
//! one, and reports where the noisy stretch behind a loud change began. It never feeds an alert
//! and never changes the gate the link uses; nothing in the core calls it.

use super::{GateChange, GateParams, NoiseGate};
use crate::time::{DurationMs, MonoMs};

/// A transition of the observed gate, in plain types.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ObservedChange {
    /// The gate turned loud. `stretch_start_ms` is when the noisy stretch behind it began (the
    /// first loud sample of the stretch), which is at or before the sample that fired.
    Loud {
        rms: f64,
        stretch_start_ms: u64,
    },
    Quiet,
}

/// Observer of a [`NoiseGate`] fed with the same inputs as the real one. Observation only.
#[derive(Debug, Clone)]
pub struct GateObserver {
    gate: NoiseGate,
}

fn params(threshold: f64, hold_ms: u64) -> GateParams {
    GateParams {
        threshold,
        hold: DurationMs::new(hold_ms),
        window: super::DEFAULT_WINDOW,
    }
}

impl GateObserver {
    pub fn new(threshold: f64, hold_ms: u64) -> Self {
        Self {
            gate: NoiseGate::new(params(threshold, hold_ms)),
        }
    }

    pub fn set_params(&mut self, threshold: f64, hold_ms: u64) {
        self.gate.set_params(params(threshold, hold_ms));
    }

    pub fn restart_hold(&mut self, now_ms: u64) {
        self.gate.restart_hold(MonoMs::new(now_ms));
    }

    pub fn is_loud(&self) -> bool {
        self.gate.is_loud()
    }

    /// Feeds one RMS sample (0..1); returns a change only on transitions.
    pub fn sample(&mut self, now_ms: u64, rms: f64) -> Option<ObservedChange> {
        let change = self.gate.sample(MonoMs::new(now_ms), rms)?;
        Some(match change {
            GateChange::Loud { rms } | GateChange::ReReport { rms } => ObservedChange::Loud {
                rms,
                stretch_start_ms: self.gate.stretch_start().map_or(now_ms, MonoMs::as_millis),
            },
            GateChange::Quiet => ObservedChange::Quiet,
        })
    }
}
