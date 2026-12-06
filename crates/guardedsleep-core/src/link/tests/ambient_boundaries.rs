//! Boundary values of the start step (`adapt-alert-volume-to-surroundings`): the clamp of the
//! fixed step and the answer limit, at, below and above the edge.

use super::common::*;
use crate::link::ambient::ANSWER_LIMIT_MS;
use crate::link::constants::VOLUME_STEPS;
use crate::link::*;

const FIXED: u8 = 1;

/// Ten frames whose quietest fifth is `level`, so the band is a loud one.
fn loud_frames() -> Vec<f64> {
    let mut frames = vec![0.25, 0.5];
    frames.extend(std::iter::repeat_n(0.75, 8));
    frames
}

/// The first volume step the audio starts at; `frames_at` is the time the platform answers.
fn first_step(adapt: bool, fixed: u8, frames_at: Option<u64>) -> Option<u8> {
    let mut l = parent();
    l.handle(0, LinkInput::SetFixedStartLevel { step: fixed });
    l.handle(0, LinkInput::SetAdaptStartVolume { enabled: adapt });
    l.handle(0, LinkInput::SetMicrophoneAllowed { allowed: adapt });
    let mut out = Vec::new();
    clocked(&mut l, at(0)).on_peer_message(alert_message(at(0), false), &mut out);
    let mut all = Vec::new();
    if let Some(t) = frames_at {
        let values = loud_frames();
        all.extend(l.handle(t, LinkInput::AmbientFrames { values }));
    }
    let mut now = frames_at.unwrap_or(0);
    while now < 4_000 {
        all.extend(l.handle(now, LinkInput::Tick));
        now += 100;
    }
    all.iter().find_map(|a| match a {
        LinkAction::Emit {
            event: LinkEvent::AlertVolumeStep { index, .. },
        } => Some(*index),
        _ => None,
    })
}

#[test]
fn a_fixed_step_at_or_above_the_step_count_starts_at_the_highest_step() {
    let highest = VOLUME_STEPS - 1;
    assert_eq!(first_step(false, highest - 1, None), Some(highest - 1));
    for fixed in [highest, VOLUME_STEPS, VOLUME_STEPS + 1] {
        assert_eq!(
            first_step(false, fixed, None),
            Some(highest),
            "fixed {fixed}"
        );
    }
}

#[test]
fn an_answer_one_millisecond_before_the_limit_counts() {
    // Loud surroundings: offset 3 above the minimum step.
    assert_eq!(first_step(true, FIXED, Some(ANSWER_LIMIT_MS - 1)), Some(3));
}

#[test]
fn an_answer_at_the_limit_is_late_and_gives_the_fixed_step() {
    assert_eq!(first_step(true, FIXED, Some(ANSWER_LIMIT_MS)), Some(FIXED));
}
