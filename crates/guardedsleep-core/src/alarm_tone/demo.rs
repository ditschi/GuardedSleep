//! What the tone picker plays: the preview and the full-volume test.

use super::recipes::resolve_alarm_tone;
use super::segments::gap;
use super::{AlarmToneDemo, AlarmToneDemoKind};

/// Pause between the soft tone and the alarm in a preview or test.
pub const DEMO_PAUSE_MS: u32 = 300;
/// A preview plays at about half of the alarm volume so it does not wake the house.
pub const PREVIEW_GAIN: f64 = 0.5;
/// Alarm cycles in a preview.
pub const PREVIEW_CYCLES: u32 = 2;
/// Length of the full-volume test in ms; whole alarm cycles are played until it is reached.
pub const TEST_MS: u32 = 8_000;

/// The preview or test sequence of the tone with this stored id (unknown gives `classic`).
pub fn alarm_tone_demo(id: &str, kind: AlarmToneDemoKind) -> AlarmToneDemo {
    let tone = resolve_alarm_tone(id);
    let cycle_ms = tone.alarm_cycle_ms().max(1);
    let (cycles, gain) = match kind {
        AlarmToneDemoKind::Preview => (PREVIEW_CYCLES, PREVIEW_GAIN),
        AlarmToneDemoKind::Test => {
            let lead = tone.soft_ms() + DEMO_PAUSE_MS;
            (
                (TEST_MS.saturating_sub(lead)).div_ceil(cycle_ms).max(1),
                1.0,
            )
        }
    };
    let mut segments = tone.soft.clone();
    segments.push(gap(DEMO_PAUSE_MS));
    for _ in 0..cycles {
        segments.extend(tone.alarm.iter().cloned());
    }
    AlarmToneDemo {
        id: tone.id,
        segments,
        gain,
    }
}
