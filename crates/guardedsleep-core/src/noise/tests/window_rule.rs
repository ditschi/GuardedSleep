//! The window rule of the gate (`alarm-on-intermittent-crying`, slice 1): loud time adds up over
//! pauses inside the window W. Timing convention: a sample every 100 ms from t = 0, each covering
//! 100 ms; "opens at t" is the time of the sample at which the loud time reaches the hold.

use super::hold::params;
use crate::noise::{GateChange, NoiseGate};
use crate::time::{DurationMs, MonoMs};

const T: f64 = 0.2;
const HOLD_MS: u64 = 5_000;
const WINDOW_MS: u64 = 30_000;

/// Feeds samples at 0, 100, ... `until_ms` (inclusive); a sample is loud when `loud_at(t)` is
/// true. Returns the time of the first change to loud.
fn first_loud(loud_at: impl Fn(u64) -> bool, until_ms: u64) -> Option<u64> {
    let mut g = NoiseGate::new(params(T, HOLD_MS));
    g.set_window(DurationMs::new(WINDOW_MS));
    (0..=until_ms / 100).map(|i| i * 100).find(|&t| {
        let rms = if loud_at(t) { 0.5 } else { 0.01 };
        matches!(g.sample(MonoMs::new(t), rms), Some(GateChange::Loud { .. }))
    })
}

/// Loud for `on` ms at the start of every `period` ms.
fn cycle(on: u64, period: u64) -> impl Fn(u64) -> bool {
    move |t| t % period < on
}

// spec: audio-monitoring/short-cries-with-pauses-add-up
#[test]
fn two_seconds_on_three_off_opens_at_10_9_s() {
    assert_eq!(first_loud(cycle(2_000, 5_000), 60_000), Some(10_900));
}

// spec: audio-monitoring/stretch-expiry-keeps-the-loud-time
#[test]
fn the_stretch_expiry_keeps_the_loud_time() {
    // 1 s on / 3 s off: the stretch expires in every pause, yet the fifth second of loud time
    // is reached in the fifth cry (4 x 1 s before it, 1 s in it), 16.9 s from the start.
    assert_eq!(first_loud(cycle(1_000, 4_000), 60_000), Some(16_900));
}

// spec: audio-monitoring/old-rule-coverage-stays-within-the-last-hold-time
#[test]
fn old_rule_coverage_stays_over_the_last_hold() {
    // 0.5 s on / 1.5 s off never expires the stretch; the last hold (5 s) holds at most 1.5 s of
    // loud time, so only the window rule (5.0 s of loud time at 18.4 s) opens, not coverage at 8.4 s.
    assert_eq!(first_loud(cycle(500, 2_000), 60_000), Some(18_400));
}

// spec: audio-monitoring/continuous-cry-opens-at-the-hold-time
#[test]
fn continuous_cry_opens_at_4_9_s() {
    assert_eq!(first_loud(|_| true, 10_000), Some(4_900));
}
