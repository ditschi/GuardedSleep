//! The audio tail's end and its cap (`noise-hold-and-audio-tail`).

use crate::link::audio::tail_open;
use crate::link::constants::AUDIO_TAIL_CAP_MS;

#[test]
fn the_tail_never_ends_before_the_gate_release() {
    // spec: audio-monitoring/minimum-tail-is-today-s-behaviour
    assert!(tail_open(1_999, Some(0), None, 2_000));
    assert!(!tail_open(2_000, Some(0), None, 2_000));
}

#[test]
fn a_sound_without_a_loud_sample_has_no_tail() {
    // spec: audio-monitoring/sound-that-never-passed-the-hold-time-leaves-no-tail
    assert!(!tail_open(0, None, None, 60_000));
}

#[test]
fn the_cap_closes_a_tail_three_minutes_after_the_gate_turned_quiet() {
    // spec: audio-monitoring/cap-boundary
    // The settings keep a tail at 60 s; the cap is the backstop for a tail that outlives it.
    let quiet_at = 10_000;
    let long_tail = 10 * AUDIO_TAIL_CAP_MS;
    assert!(tail_open(
        quiet_at + AUDIO_TAIL_CAP_MS - 1,
        Some(0),
        Some(quiet_at),
        long_tail
    ));
    assert!(!tail_open(
        quiet_at + AUDIO_TAIL_CAP_MS,
        Some(0),
        Some(quiet_at),
        long_tail
    ));
}

#[test]
fn a_loud_gate_is_never_cut() {
    // spec: audio-monitoring/a-long-cry-is-not-cut-by-the-cap
    // No quiet time while the gate is loud: the cap does not apply.
    assert!(tail_open(
        10 * AUDIO_TAIL_CAP_MS - 1,
        Some(0),
        None,
        10 * AUDIO_TAIL_CAP_MS
    ));
}
