//! The start step follows the surroundings (`adapt-alert-volume-to-surroundings`, requirement
//! "Alert start step follows the surroundings"): the core asks for one measurement when the sound
//! of an alert is due and starts the audio at a step from the ambient level. Red until task 1.2.

use super::common::*;
use crate::link::*;

/// The platform answers this long after the alert starts, well inside the 1 500 ms limit.
const ANSWER_AT_MS: u64 = 1_000;
const ALERT_AT_MS: u64 = 0;

/// Ten frames of a live microphone whose ambient level (the quietest fifth: the second lowest
/// frame) is exactly `level`, with some variance so the capture is not "constant".
fn frames_at(level: f64) -> Vec<f64> {
    let mut frames = vec![level * 0.5, level];
    frames.extend(std::iter::repeat_n(level * 1.5, 8));
    frames
}

/// What a parent with the setting on did for one alert.
struct Outcome {
    requested: Vec<(u64, u64)>,
    steps: Vec<(u64, u8)>,
}

/// A parent with "Sound and vibration" and the setting on; an alert starts at `ALERT_AT_MS`, the
/// platform answers with `frames` at `ANSWER_AT_MS`, and the clock runs on until 4 s.
fn alert_with_frames(frames: Vec<f64>) -> Outcome {
    let mut l = parent();
    l.handle(0, LinkInput::SetAdaptStartVolume { enabled: true });
    l.handle(0, LinkInput::SetMicrophoneAllowed { allowed: true });
    let mut out = Vec::new();
    clocked(&mut l, at(ALERT_AT_MS))
        .on_peer_message(alert_message(at(ALERT_AT_MS), false), &mut out);
    let mut all: Vec<(u64, LinkAction)> = out.into_iter().map(|a| (ALERT_AT_MS, a)).collect();
    let mut now = ALERT_AT_MS;
    while now < 4_000 {
        now += 100;
        if now == ANSWER_AT_MS {
            let values = frames.clone();
            let acts = l.handle(now, LinkInput::AmbientFrames { values });
            all.extend(acts.into_iter().map(|a| (now, a)));
        }
        all.extend(l.handle(now, LinkInput::Tick).into_iter().map(|a| (now, a)));
    }
    let requested = all
        .iter()
        .filter_map(|(t, a)| match a {
            LinkAction::MeasureAmbient { window_ms } => Some((*t, *window_ms)),
            _ => None,
        })
        .collect();
    let steps = all
        .iter()
        .filter_map(|(t, a)| match a {
            LinkAction::Emit {
                event: LinkEvent::AlertVolumeStep { index, .. },
            } => Some((*t, *index)),
            _ => None,
        })
        .collect();
    Outcome { requested, steps }
}

/// The step the audio starts at for an alert with this ambient level.
fn start_step_for(level: f64) -> u8 {
    let outcome = alert_with_frames(frames_at(level));
    assert_eq!(
        outcome.requested,
        vec![(ALERT_AT_MS, 1_000)],
        "one measurement of 1 000 ms is asked at the alert start"
    );
    outcome
        .steps
        .first()
        .map(|(_, index)| *index)
        .expect("the audio starts")
}

#[test]
// spec: parent-alerts/silent-bedroom
fn a_silent_bedroom_starts_at_the_minimum_step() {
    assert_eq!(start_step_for(0.002), 0);
}

#[test]
// spec: parent-alerts/party
fn a_party_starts_two_steps_above_the_minimum() {
    assert_eq!(start_step_for(0.08), 2);
}

#[test]
// spec: parent-alerts/band-edges
fn the_band_edges_give_offsets_0_1_1_2_2_3() {
    let edges = [0.0099, 0.01, 0.0499, 0.05, 0.1499, 0.15];
    let starts: Vec<u8> = edges.iter().map(|level| start_step_for(*level)).collect();
    assert_eq!(starts, vec![0, 1, 1, 2, 2, 3]);
}

#[test]
// spec: parent-alerts/very-loud-surroundings-stay-below-the-maximum
fn very_loud_surroundings_never_start_at_the_maximum_step() {
    let highest = crate::link::constants::VOLUME_STEPS - 1;
    assert_eq!(start_step_for(0.5), highest - 1);
}

#[test]
// spec: parent-alerts/single-bang
fn a_single_bang_does_not_raise_the_start() {
    let mut frames = vec![0.002; 9];
    frames.push(0.9);
    // Nine equal frames and one bang: a live microphone, the quietest fifth is 0.002.
    frames[0] = 0.0015;
    let outcome = alert_with_frames(frames);
    assert_eq!(outcome.requested.len(), 1, "{:?}", outcome.requested);
    assert_eq!(outcome.steps.first().map(|(_, i)| *i), Some(0));
}
