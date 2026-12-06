//! The adapted start enters the step schedule of the sibling change as its first index
//! (`adapt-alert-volume-to-surroundings`, requirement "Adapted start keeps the safety net").
//! Steps come `VOLUME_STEP_MS` apart counted from the sound start; the first audio step follows
//! the first tone by `ALERT_TONE_MS`.

use super::ambient_scene::{Scene, live};
use crate::link::constants::{ALERT_TONE_MS, FULL_VOLUME_BOUND_MS, VOLUME_STEP_MS, VOLUME_STEPS};
use crate::link::*;

/// The sound starts at this core time (the answer arrives then).
const SOUND_AT: u64 = 1_000;

/// An alert at 0 whose ambient level gives `level`, answered at `SOUND_AT`, then 100 s of noise.
fn run(level: f64) -> Scene {
    let mut s = Scene::adapting();
    s.noise(0);
    s.run_to(SOUND_AT);
    s.input(LinkInput::AmbientFrames {
        values: live(level),
    });
    s.run_to(100_000);
    s
}

#[test]
// spec: parent-alerts/adapted-start-reaches-full-volume-sooner
fn from_step_2_step_3_follows_at_20_s_and_full_volume_at_40_s() {
    let s = run(0.08);
    let highest = VOLUME_STEPS - 1;
    assert_eq!(
        s.steps(),
        vec![
            (SOUND_AT + ALERT_TONE_MS, 2),
            (SOUND_AT + VOLUME_STEP_MS, 3),
            (SOUND_AT + 2 * VOLUME_STEP_MS, highest),
        ]
    );
}

#[test]
// spec: parent-alerts/adapted-start-reaches-full-volume-sooner
fn from_the_minimum_step_full_volume_comes_at_80_s_inside_the_bound() {
    let s = run(0.002);
    let (at, index) = s.steps().last().copied().expect("steps");
    assert_eq!(
        (at, index),
        (SOUND_AT + 4 * VOLUME_STEP_MS, VOLUME_STEPS - 1)
    );
    assert!(at - SOUND_AT <= FULL_VOLUME_BOUND_MS);
}

#[test]
// spec: parent-alerts/adapted-start-reaches-full-volume-sooner
fn a_higher_start_never_reaches_full_volume_later() {
    let full = |level: f64| run(level).steps().last().map(|(at, _)| *at);
    assert!(full(0.08) <= full(0.002));
    assert!(full(0.5) <= full(0.08));
}

#[test]
// spec: parent-alerts/tone-repeats-at-the-step-level
fn the_tone_repeats_at_each_step_without_a_new_request() {
    let s = run(0.08);
    assert_eq!(
        s.tones(),
        vec![
            (SOUND_AT, 2),
            (SOUND_AT + VOLUME_STEP_MS, 3),
            (SOUND_AT + 2 * VOLUME_STEP_MS, 4),
        ]
    );
    assert_eq!(s.requests(), vec![0]);
}
