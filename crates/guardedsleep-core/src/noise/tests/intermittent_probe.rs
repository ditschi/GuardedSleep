//! Probe: intermittent crying against the real noise gate (investigation, no production change).
//!
//! Every test asserts what the CURRENT code does, with frames at the real 100 ms cadence; the
//! comment per test says whether that is the suspected gap. A gap between loud samples of
//! `RELEASE_MS` (2 s) or more ends the stretch (`stretch.rs` `is_expired`, `gate.rs` `sample`), so
//! the next cry starts a stretch from zero and has to hold on its own.

use super::hold::{T, params};
use crate::noise::{GateChange, NoiseGate};
use crate::time::MonoMs;

const FRAME: u64 = 100;

/// Feeds `cry_ms` loud, `pause_ms` quiet, repeated until `total_ms`; returns when the gate first
/// turned loud (time of the sample that fired), if ever.
fn first_alert(hold_ms: u64, cry_ms: u64, pause_ms: u64, total_ms: u64) -> Option<u64> {
    let mut g = NoiseGate::new(params(T, hold_ms));
    let period = cry_ms + pause_ms;
    let mut t = 0;
    while t <= total_ms {
        let rms = if t % period < cry_ms { 0.5 } else { 0.0 };
        if let Some(GateChange::Loud { .. }) = g.sample(MonoMs::new(t), rms) {
            return Some(t);
        }
        t += FRAME;
    }
    None
}

#[test]
// Case A, suspected gap CONFIRMED: 2 s cry / 3 s pause for 60 s never opens the gate at hold 5 s,
// 3 s or 2 s (a 2 s cry has 1.9 s between its first and last sample, below even a 2 s hold).
fn a_two_second_cry_every_five_seconds_never_alerts() {
    for hold in [5_000, 3_000, 2_000] {
        assert_eq!(first_alert(hold, 2_000, 3_000, 60_000), None, "hold {hold}");
    }
}

#[test]
// Case B, suspected gap CONFIRMED: pauses just over the release never alert, whatever the cry
// length below the hold, and a 4.9 s cry with a 2 s pause does not either.
fn pauses_just_over_the_release_never_alert() {
    assert_eq!(first_alert(5_000, 3_000, 2_500, 60_000), None);
    assert_eq!(first_alert(5_000, 4_000, 2_100, 60_000), None);
    assert_eq!(first_alert(5_000, 4_900, 2_000, 60_000), None);
}

#[test]
// Edge numbers: the longest quiet pause that still alerts is 1.8 s (1.9 s between loud samples
// at 100 ms frames); 1.9 s of quiet makes a 2.0 s gap, which ends the stretch. For 2 s, 3 s and
// 4 s cries alike. Not a separate gap: it is the 2 s release.
fn the_longest_pause_that_still_alerts_is_one_point_eight_seconds() {
    for cry in [2_000, 3_000, 4_000] {
        assert!(
            first_alert(5_000, cry, 1_800, 120_000).is_some(),
            "cry {cry}"
        );
        assert_eq!(first_alert(5_000, cry, 1_900, 120_000), None, "cry {cry}");
    }
}

#[test]
// Case D, control, NOT a gap: 4 s cry / 1.5 s pause is one stretch and opens at 5.5 s, the first
// loud sample after the 5 s hold (the sample at 5.0 s lies in the pause).
fn a_four_second_cry_with_a_one_and_a_half_second_pause_alerts_at_five_and_a_half_seconds() {
    assert_eq!(first_alert(5_000, 4_000, 1_500, 60_000), Some(5_500));
}

#[test]
// A shorter pause can alert at exactly 5.0 s; a 2 s cry needs the loud-cover half rule too, so
// 2 s / 1.0 s fires only at 6.0 s. Not a gap, shows the cover rule (gate.rs has_held).
fn the_half_cover_rule_delays_the_alert_for_sparse_cries() {
    assert_eq!(first_alert(5_000, 2_000, 0, 60_000), Some(5_000));
    assert_eq!(first_alert(5_000, 2_000, 1_000, 60_000), Some(6_000));
}
