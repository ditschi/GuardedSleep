//! Copies of the parent's alert events for the user's own outputs (`add-local-alert-outputs`,
//! design D1): which events go out and what their JSON holds. The core has no clock: the platform
//! passes the wall time with every render.
//!
//! Red stage of slice 1: the signatures are real, the behaviour is still missing.

use serde::{Deserialize, Serialize};

use crate::link::LinkEvent;

/// One event of the output set. It carries no time stamp (the platform renders it with its wall
/// clock) and no identifier of a person or device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum OutputEvent {
    NoiseAlertStarted {
        level: u8,
    },
    VolumeStep {
        step: u8,
        level: u8,
    },
    NoiseAlertEnded {
        reacted: bool,
    },
    /// The pause ends `in_ms` after the event (the core clock has no calendar).
    PauseStarted {
        in_ms: u64,
    },
    ConnectionAlarm {
        stage: u8,
    },
    BabyBatteryLow {
        percent: u8,
        critical: bool,
    },
    Test,
}

/// A noise level (RMS, 0..1) on the level meter's 0 to 100 scale.
pub fn meter_level(_rms: f64) -> u8 {
    0
}

/// Maps link events to output events; it keeps what a single event cannot tell (the last noise
/// level, whether an alert is open, the last connection stage).
#[derive(Debug, Default)]
pub struct OutputMapper {}

impl OutputMapper {
    pub fn new() -> Self {
        Self::default()
    }

    /// The level of the latest noise report, before the events it causes are observed.
    pub fn note_noise_level(&mut self, _rms: f64) {}

    /// The output events that `event` causes at core time `now_ms`, in order.
    pub fn observe(&mut self, _now_ms: u64, _event: &LinkEvent) -> Vec<OutputEvent> {
        Vec::new()
    }
}

/// The event as JSON text, stamped with `ts_ms` (Unix milliseconds, UTC).
pub fn render_output_json(_event: &OutputEvent, _ts_ms: u64) -> String {
    String::new()
}

#[cfg(test)]
mod tests;
