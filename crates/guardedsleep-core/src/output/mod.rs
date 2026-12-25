//! Copies of the parent's alert events for the user's own outputs (`add-local-alert-outputs`,
//! design D1): which events go out and what their JSON holds. The core has no clock: the platform
//! passes the wall time with every render.
//!
//! Red stage of slice 1: the signatures are real, the behaviour is still missing.

// Ids and samples arrive from the platform: return errors instead of panicking (AGENTS.md §5.3).
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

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

/// Lowest and highest level of the meter in dBFS; the UI meter uses the same scale.
const METER_FLOOR_DBFS: f64 = -60.0;
const METER_CEIL_DBFS: f64 = -10.0;

/// A noise level (RMS, 0..1) on the level meter's 0 to 100 scale.
pub fn meter_level(rms: f64) -> u8 {
    let db = 20.0 * rms.max(1e-9).log10();
    let fraction = ((db - METER_FLOOR_DBFS) / (METER_CEIL_DBFS - METER_FLOOR_DBFS)).clamp(0.0, 1.0);
    // The fraction is within 0..=1, so the rounded value fits.
    (fraction * 100.0).round() as u8
}

/// Maps link events to output events; it keeps what a single event cannot tell (the last noise
/// level, whether an alert is open, the last connection stage).
#[derive(Debug, Default)]
pub struct OutputMapper {
    alert_open: bool,
    stage: u8,
    level: u8,
}

/// The first connection level that is an alarm (sound and vibration start there).
const ALARM_FROM_LEVEL: u8 = 2;

impl OutputMapper {
    pub fn new() -> Self {
        Self::default()
    }

    /// The level of the latest noise report, before the events it causes are observed.
    pub fn note_noise_level(&mut self, rms: f64) {
        self.level = meter_level(rms);
    }

    /// The output events that `event` causes at core time `now_ms`, in order.
    pub fn observe(&mut self, now_ms: u64, event: &LinkEvent) -> Vec<OutputEvent> {
        match event {
            // A compressed test alert is not an alarm for the user's outputs.
            LinkEvent::NoiseAlertStarted { test: true, .. } => Vec::new(),
            LinkEvent::NoiseAlertStarted { .. } => {
                self.alert_open = true;
                vec![OutputEvent::NoiseAlertStarted { level: self.level }]
            }
            LinkEvent::AlertVolumeStep { index, .. } if self.alert_open => {
                vec![OutputEvent::VolumeStep {
                    step: *index,
                    level: self.level,
                }]
            }
            LinkEvent::NoiseEnded { reacted, .. } => self.end_alert(*reacted),
            LinkEvent::PauseStarted { until_ms, .. } => {
                // A pause acknowledges the running alert; the core ends that event only later.
                let mut out = self.end_alert(true);
                out.push(OutputEvent::PauseStarted {
                    in_ms: until_ms.saturating_sub(now_ms),
                });
                out
            }
            LinkEvent::LowBattery { pct, critical } => vec![OutputEvent::BabyBatteryLow {
                percent: *pct,
                critical: *critical,
            }],
            LinkEvent::Status { status } => self.connection_stage(status.level),
            _ => Vec::new(),
        }
    }

    fn end_alert(&mut self, reacted: bool) -> Vec<OutputEvent> {
        if !std::mem::take(&mut self.alert_open) {
            return Vec::new();
        }
        vec![OutputEvent::NoiseAlertEnded { reacted }]
    }

    /// One event per rising alarm stage; a drop below the alarm levels starts over.
    fn connection_stage(&mut self, level: u8) -> Vec<OutputEvent> {
        if level < ALARM_FROM_LEVEL {
            self.stage = 0;
            return Vec::new();
        }
        let rose = level > self.stage;
        self.stage = level;
        if rose {
            vec![OutputEvent::ConnectionAlarm { stage: level }]
        } else {
            Vec::new()
        }
    }
}

/// The event as JSON text, stamped with `ts_ms` (Unix milliseconds, UTC). Keys come in the order
/// of the spec: `event`, `ts`, then the fields of the event.
pub fn render_output_json(event: &OutputEvent, ts_ms: u64) -> String {
    let ts = iso_utc(ts_ms);
    match event {
        OutputEvent::NoiseAlertStarted { level } => {
            format!(r#"{{"event":"noise_alert_started","ts":"{ts}","level":{level}}}"#)
        }
        OutputEvent::VolumeStep { step, level } => {
            format!(r#"{{"event":"volume_step","ts":"{ts}","step":{step},"level":{level}}}"#)
        }
        OutputEvent::NoiseAlertEnded { reacted } => {
            format!(r#"{{"event":"noise_alert_ended","ts":"{ts}","reacted":{reacted}}}"#)
        }
        OutputEvent::PauseStarted { in_ms } => {
            let until = iso_utc(ts_ms.saturating_add(*in_ms));
            format!(r#"{{"event":"pause_started","ts":"{ts}","until":"{until}"}}"#)
        }
        OutputEvent::ConnectionAlarm { stage } => {
            format!(r#"{{"event":"connection_alarm","ts":"{ts}","stage":{stage}}}"#)
        }
        OutputEvent::BabyBatteryLow { percent, critical } => format!(
            r#"{{"event":"baby_battery_low","ts":"{ts}","percent":{percent},"critical":{critical}}}"#
        ),
        OutputEvent::Test => format!(r#"{{"event":"test","ts":"{ts}"}}"#),
    }
}

/// `YYYY-MM-DD` of the day `days` after 1970-01-01 (proleptic Gregorian calendar).
pub fn civil_date(days: u64) -> String {
    // Howard Hinnant's civil-from-days algorithm, in unsigned arithmetic because the epoch is at 0
    // and the clock never goes before it. It counts from 1 March of year 0 in eras of 400 years,
    // which puts the leap day at the end of each year.
    // https://howardhinnant.github.io/date_algorithms.html#civil_from_days
    let z = days.saturating_add(719_468);
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// `2026-12-05T03:12:05Z` for Unix milliseconds (whole seconds; proleptic Gregorian calendar).
fn iso_utc(ms: u64) -> String {
    let secs = ms / 1000;
    let (days, rem) = (secs / 86_400, secs % 86_400);
    let (h, m, s) = (rem / 3_600, rem % 3_600 / 60, rem % 60);
    format!("{}T{h:02}:{m:02}:{s:02}Z", civil_date(days))
}

#[cfg(test)]
mod tests;
