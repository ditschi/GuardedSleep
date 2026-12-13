//! The audio tail's end and its cap (`noise-hold-and-audio-tail`).

use crate::link::audio_tail::AudioTail;
use crate::link::constants::AUDIO_TAIL_CAP_MS;
use crate::time::{DurationMs, MonoMs};

fn at(ms: u64) -> MonoMs {
    MonoMs::new(ms)
}

/// A tail of `length_ms` whose last loud sample was at 0, with the gate quiet since `quiet_ms`.
fn tail(length_ms: u64, quiet_ms: Option<u64>) -> AudioTail {
    let mut t = AudioTail::new(DurationMs::new(length_ms));
    t.gate_loud(at(0));
    if let Some(quiet) = quiet_ms {
        t.gate_quiet(at(quiet));
    }
    t
}

#[test]
fn the_tail_never_ends_before_the_gate_release() {
    // spec: audio-monitoring/minimum-tail-is-today-s-behaviour
    let t = tail(2_000, None);
    assert!(t.is_open(at(1_999)));
    assert!(!t.is_open(at(2_000)));
}

#[test]
fn a_sound_without_a_loud_sample_has_no_tail() {
    // spec: audio-monitoring/sound-that-never-passed-the-hold-time-leaves-no-tail
    let t = AudioTail::new(DurationMs::new(60_000));
    assert!(!t.is_open(at(0)));
}

#[test]
fn the_cap_closes_a_tail_three_minutes_after_the_gate_turned_quiet() {
    // spec: audio-monitoring/cap-boundary
    // The settings keep a tail at 60 s; the cap is the backstop for a tail that outlives it.
    let quiet_at = 10_000;
    let t = tail(10 * AUDIO_TAIL_CAP_MS, Some(quiet_at));
    assert!(t.is_open(at(quiet_at + AUDIO_TAIL_CAP_MS - 1)));
    assert!(!t.is_open(at(quiet_at + AUDIO_TAIL_CAP_MS)));
}

#[test]
fn a_loud_gate_is_never_cut() {
    // spec: audio-monitoring/a-long-cry-is-not-cut-by-the-cap
    // No quiet time while the gate is loud: the cap does not apply.
    let t = tail(10 * AUDIO_TAIL_CAP_MS, None);
    assert!(t.is_open(at(10 * AUDIO_TAIL_CAP_MS - 1)));
}
