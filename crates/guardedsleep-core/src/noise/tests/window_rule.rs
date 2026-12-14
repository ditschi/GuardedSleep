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
    first_loud_in(WINDOW_MS, 100, loud_at, until_ms)
}

/// Like [`first_loud`] with the window and the sample interval given.
fn first_loud_in(
    window_ms: u64,
    step: u64,
    loud_at: impl Fn(u64) -> bool,
    until_ms: u64,
) -> Option<u64> {
    let mut g = NoiseGate::new(params(T, HOLD_MS));
    g.set_window(DurationMs::new(window_ms));
    (0..=until_ms / step).map(|i| i * step).find(|&t| {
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
    assert_eq!(first_loud(cycle(500, 2_000), 8_400), None);
    assert_eq!(first_loud(cycle(500, 2_000), 60_000), Some(18_400));
}

// spec: audio-monitoring/continuous-cry-opens-at-the-hold-time
#[test]
fn continuous_cry_opens_at_4_9_s() {
    assert_eq!(first_loud(|_| true, 10_000), Some(4_900));
}

// spec: audio-monitoring/dense-sound-opens-as-today-union
#[test]
fn dense_sound_opens_at_5_s_by_the_old_rule() {
    // 2 s on / 1.5 s off: the window rule alone would open at 7.9 s.
    assert_eq!(first_loud(cycle(2_000, 3_500), 60_000), Some(5_000));
}

// spec: audio-monitoring/sparse-cries-never-add-up-failure-guard
#[test]
fn sparse_cries_never_add_up() {
    assert_eq!(first_loud(cycle(2_000, 20_000), 300_000), None);
}

// spec: audio-monitoring/old-loud-time-leaves-the-window
#[test]
fn old_loud_time_leaves_the_window() {
    // 2 s of loud time at 0 s, then 4 s at 32 s: the first 2 s are older than W (30 s).
    let loud = |t: u64| t < 2_000 || (32_000..36_000).contains(&t);
    assert_eq!(first_loud(loud, 60_000), None);
}

// spec: audio-monitoring/gate-still-turns-quiet-after-2-seconds
#[test]
fn gate_turns_quiet_two_seconds_after_the_last_loud_sample() {
    let mut g = NoiseGate::new(params(T, HOLD_MS));
    g.set_window(DurationMs::new(WINDOW_MS));
    let mut quiet_at = None;
    for t in (0..=12_000).step_by(100) {
        let rms = if t <= 6_000 { 0.5 } else { 0.01 };
        if matches!(g.sample(MonoMs::new(t), rms), Some(GateChange::Quiet)) {
            quiet_at = Some(t);
        }
    }
    assert_eq!(quiet_at, Some(8_000));
}

// spec: audio-monitoring/door-slams
// spec: audio-monitoring/continuous-sound-shorter-than-the-hold-time
#[test]
fn a_sound_shorter_than_the_hold_does_not_open() {
    assert_eq!(first_loud(|t| t < 4_000, 60_000), None);
    assert_eq!(first_loud(|t| t < 300, 60_000), None);
}

// spec: audio-monitoring/baby-cries
#[test]
fn a_crying_baby_opens_the_gate() {
    assert!(first_loud(|t| t >= 3_000, 60_000).is_some());
}

// spec: audio-monitoring/talking-with-natural-pauses
#[test]
fn talking_with_pauses_opens_when_the_loud_time_reaches_the_hold() {
    // 1.5 s of speech, 0.2 s of pause: 5.2 s or more of loud time within 6 s.
    let opened = first_loud(cycle(1_500, 1_700), 6_000);
    assert!(opened.is_some_and(|t| t <= 6_000), "{opened:?}");
}

// spec: audio-monitoring/crying-after-a-long-noisy-background-failure-guard
#[test]
fn crying_after_a_noisy_background_opens_within_the_hold_and_a_sample() {
    // A TV for 2 s in every 30 s for a minute, then a continuous cry.
    let loud = |t: u64| t >= 60_000 || t % 30_000 < 2_000;
    let opened = first_loud(loud, 90_000).expect("opens");
    assert!((60_000..=65_100).contains(&opened), "{opened}");
}

// spec: audio-monitoring/sparse-samples
#[test]
fn one_sample_a_second_with_a_continuous_cry_opens_after_the_hold() {
    assert_eq!(
        first_loud_in(WINDOW_MS, 1_000, |_| true, 60_000),
        Some(5_000)
    );
}

// spec: audio-monitoring/window-of-twice-the-hold-time-keeps-the-old-coverage
#[test]
fn a_window_of_twice_the_hold_stays_quiet_for_two_on_three_off() {
    assert_eq!(
        first_loud_in(10_000, 100, cycle(2_000, 5_000), 60_000),
        None
    );
}

// spec: audio-monitoring/background-loud-for-a-quarter-of-the-time-alerts
#[test]
fn a_fan_loud_for_a_quarter_of_the_time_alerts_unless_the_window_is_short() {
    assert_eq!(
        first_loud_in(20_000, 100, cycle(1_000, 4_000), 60_000),
        Some(16_900)
    );
    assert_eq!(
        first_loud_in(10_000, 100, cycle(1_000, 4_000), 60_000),
        None
    );
}

// spec: audio-monitoring/gate-turns-loud-after-hold-time-and-coverage
// spec: audio-monitoring/coverage-counts-only-the-last-hold-time
#[test]
fn the_old_rule_opens_on_coverage_of_the_last_hold_alone() {
    // A knock every second for 30 s (3 s of loud time in a 10 s window), then a continuous cry:
    // the stretch lasted the hold and the last hold is half covered at about 2.5 s into the cry,
    // long before the window (10 s) holds 5 s of loud time.
    let loud = |t: u64| t >= 30_000 || t % 1_000 < 100;
    let opened = first_loud_in(10_000, 100, loud, 60_000).expect("opens");
    assert!((31_900..=32_600).contains(&opened), "{opened}");
}

// spec: audio-monitoring/loud-time-is-not-counted-again-after-the-gate-turns-quiet
#[test]
fn loud_time_is_not_counted_again_after_the_gate_turns_quiet() {
    let mut g = NoiseGate::new(params(T, HOLD_MS));
    g.set_window(DurationMs::new(WINDOW_MS));
    let mut loud_changes = 0;
    for t in (0..=40_000).step_by(100) {
        // A cry of 6 s, then a sound of 2 s shortly after the gate turned quiet (7.9 s).
        let loud = t < 6_000 || (10_000..12_000).contains(&t);
        let c = g.sample(MonoMs::new(t), if loud { 0.5 } else { 0.01 });
        loud_changes += usize::from(matches!(c, Some(GateChange::Loud { .. })));
    }
    assert_eq!(loud_changes, 1);
}

// spec: audio-monitoring/throttled-tab-alternating-loud-samples
#[test]
fn a_throttled_tab_with_alternating_loud_samples_opens_after_five_seconds() {
    // Two samples a second, every second one loud, the first at t = 0: each loud sample after a
    // quiet one covers the 500 ms since the previous sample for the old rule, which opens the
    // gate at 5 s, as on main. (At one sample a second the 2 s release ends every stretch, on
    // main as well, so the pattern never opens there.)
    assert_eq!(
        first_loud_in(WINDOW_MS, 500, |t| t % 1_000 == 0, 30_000),
        Some(5_000)
    );
}

// spec: audio-monitoring/lone-knock-after-a-gap-in-the-samples
#[test]
fn a_lone_loud_sample_after_a_gap_counts_at_most_100_ms() {
    // Hold 0.5 s. One quiet sample, no samples for 1.8 s, then loud samples every 100 ms. The
    // first loud sample covers 1.8 s of silence and counts 100 ms: the loud time reaches the hold
    // with the fifth loud sample, not with the first.
    let mut g = NoiseGate::new(params(T, 500));
    g.set_window(DurationMs::new(WINDOW_MS));
    let _ = g.sample(MonoMs::new(100), 0.01);
    let opened = (1_900..=3_000)
        .step_by(100)
        .find(|&t| matches!(g.sample(MonoMs::new(t), 0.5), Some(GateChange::Loud { .. })));
    assert_eq!(opened, Some(2_300));
}

// spec: audio-monitoring/window-beyond-the-sample-buffer
#[test]
fn a_window_of_60_seconds_counts_its_whole_length_at_100_and_50_ms_samples() {
    // 0.5 s on / 3.5 s off: five seconds of loud time take ten cries, so the gate opens in the
    // tenth cry at about 36.4 s, which a 30 s window never reaches (it holds eight cries).
    for step in [100, 50] {
        let opened = first_loud_in(60_000, step, cycle(500, 4_000), 120_000).expect("opens");
        assert!((36_000..=36_600).contains(&opened), "{step}: {opened}");
        assert_eq!(
            first_loud_in(30_000, step, cycle(500, 4_000), 120_000),
            None
        );
    }
}
