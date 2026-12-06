//! Without a usable measurement the audio starts at the fixed start level, and never waits longer
//! than 1 500 ms (`adapt-alert-volume-to-surroundings`, requirement "Fixed start level without a
//! usable measurement"). Every test drives the real `Link::handle` at millisecond resolution.

use super::common::*;
use crate::link::*;

/// What the platform does after the request.
enum Reply {
    Frames(Vec<f64>),
    Unavailable,
    Nothing,
}

struct Setup {
    adapt: bool,
    allowed: bool,
    fixed: Option<u8>,
    answer_at: u64,
    reply: Reply,
}

/// The default: the setting on, permission granted, answered at 1 000 ms.
fn setup(reply: Reply) -> Setup {
    Setup {
        adapt: true,
        allowed: true,
        fixed: None,
        answer_at: 1_000,
        reply,
    }
}

struct Outcome {
    requested: Vec<u64>,
    sound_due: Vec<u64>,
    steps: Vec<u8>,
}

/// A parent with the settings of `setup` applied.
fn configured(setup: &Setup) -> Link {
    let mut l = parent();
    l.handle(
        0,
        LinkInput::SetAdaptStartVolume {
            enabled: setup.adapt,
        },
    );
    l.handle(
        0,
        LinkInput::SetMicrophoneAllowed {
            allowed: setup.allowed,
        },
    );
    if let Some(step) = setup.fixed {
        l.handle(0, LinkInput::SetFixedStartLevel { step });
    }
    l
}

/// The platform's answer to the request, if it gives one.
fn reply_input(reply: &Reply) -> Option<LinkInput> {
    match reply {
        Reply::Frames(values) => Some(LinkInput::AmbientFrames {
            values: values.clone(),
        }),
        Reply::Unavailable => Some(LinkInput::AmbientUnavailable),
        Reply::Nothing => None,
    }
}

/// An alert at 0 ms; one tick per millisecond until 4 s; the reply goes in before that tick.
fn run(setup: Setup) -> Outcome {
    let mut l = configured(&setup);
    let mut out = Vec::new();
    clocked(&mut l, at(0)).on_peer_message(alert_message(at(0), false), &mut out);
    let mut all: Vec<(u64, LinkAction)> = out.into_iter().map(|a| (0, a)).collect();
    for now in 1..=4_000u64 {
        if let Some(input) = reply_input(&setup.reply).filter(|_| now == setup.answer_at) {
            all.extend(l.handle(now, input).into_iter().map(|a| (now, a)));
        }
        all.extend(l.handle(now, LinkInput::Tick).into_iter().map(|a| (now, a)));
    }
    outcome_of(&all)
}

/// What the actions say about the request, the sound and the steps.
fn outcome_of(all: &[(u64, LinkAction)]) -> Outcome {
    let mut outcome = Outcome {
        requested: vec![],
        sound_due: vec![],
        steps: vec![],
    };
    for (t, action) in all {
        match action {
            LinkAction::MeasureAmbient { .. } => outcome.requested.push(*t),
            LinkAction::Emit {
                event:
                    LinkEvent::AlertChannelDue {
                        channel: AlertChannel::Sound,
                        ..
                    },
            } => outcome.sound_due.push(*t),
            LinkAction::Emit {
                event: LinkEvent::AlertVolumeStep { index, .. },
            } => outcome.steps.push(*index),
            _ => {}
        }
    }
    outcome
}

/// Live-looking frames whose ambient level is `level`.
fn live(level: f64) -> Vec<f64> {
    let mut frames = vec![level * 0.5, level];
    frames.extend(std::iter::repeat_n(level * 1.5, 8));
    frames
}

/// The audio started at the fixed step `step` (default 0) at `sound_at` ms, after one request
/// (or none when `asked` is false).
fn assert_fixed(o: &Outcome, step: u8, sound_at: u64, asked: bool) {
    assert_eq!(o.requested.len(), usize::from(asked), "{:?}", o.requested);
    assert_eq!(o.sound_due, vec![sound_at]);
    assert_eq!(o.steps.first(), Some(&step));
}

#[test]
// spec: parent-alerts/microphone-permission-denied-failure
fn without_the_permission_nothing_is_asked_and_the_sound_starts_at_once() {
    let mut s = setup(Reply::Nothing);
    s.allowed = false;
    assert_fixed(&run(s), 0, 0, false);
}

#[test]
// spec: parent-alerts/microphone-permission-denied-failure
fn with_the_setting_off_nothing_is_asked_either() {
    let mut s = setup(Reply::Nothing);
    s.adapt = false;
    assert_fixed(&run(s), 0, 0, false);
}

#[test]
// spec: parent-alerts/capture-silenced-by-the-system-failure
fn silent_frames_start_at_the_fixed_level() {
    let alternating: Vec<f64> = (0..10)
        .map(|i| if i % 2 == 0 { 0.0 } else { 1e-7 })
        .collect();
    for frames in [vec![0.0; 10], vec![1e-7; 10], alternating] {
        let mut s = setup(Reply::Frames(frames));
        s.fixed = Some(1);
        assert_fixed(&run(s), 1, 1_000, true);
    }
}

#[test]
// spec: parent-alerts/constant-frames-failure
fn ten_equal_frames_are_no_live_microphone() {
    let mut s = setup(Reply::Frames(vec![0.01; 10]));
    s.fixed = Some(1);
    assert_fixed(&run(s), 1, 1_000, true);
}

#[test]
// spec: parent-alerts/quiet-room-is-not-silence
fn nine_frames_at_1e_6_and_one_at_2e_6_are_a_quiet_room() {
    let mut frames = vec![1e-6; 9];
    frames.push(2e-6);
    let mut s = setup(Reply::Frames(frames));
    s.fixed = Some(2);
    // Measured, so the minimum step and not the fixed step 2.
    assert_fixed(&run(s), 0, 1_000, true);
}

#[test]
// spec: parent-alerts/invalid-frames-failure
fn nan_negative_too_large_and_too_few_frames_start_at_the_fixed_level() {
    let with = |bad: f64| [live(0.002)[..9].to_vec(), vec![bad]].concat();
    let cases = [
        with(f64::NAN),
        with(-0.001),
        with(1.0001),
        live(0.002)[..4].to_vec(),
    ];
    for frames in cases {
        let mut s = setup(Reply::Frames(frames.clone()));
        s.fixed = Some(1);
        assert_fixed(&run(s), 1, 1_000, true);
    }
    // Five frames are enough, a value of exactly 0.0 or 1.0 is valid.
    let edge = vec![0.0, 1.0, 0.5, 0.5, 0.5];
    let mut s = setup(Reply::Frames(edge));
    s.fixed = Some(1);
    assert_fixed(&run(s), 0, 1_000, true);
}

#[test]
// spec: parent-alerts/measurement-too-late-failure
fn an_answer_at_1499_ms_counts() {
    let mut s = setup(Reply::Frames(live(0.08)));
    s.answer_at = 1_499;
    assert_fixed(&run(s), 2, 1_499, true);
}

#[test]
// spec: parent-alerts/measurement-too-late-failure
fn no_answer_starts_the_sound_at_1500_ms_at_the_fixed_level() {
    let mut s = setup(Reply::Nothing);
    s.fixed = Some(1);
    assert_fixed(&run(s), 1, 1_500, true);
}

#[test]
// spec: parent-alerts/measurement-too-late-failure
fn an_answer_at_1501_ms_changes_nothing() {
    let mut s = setup(Reply::Frames(live(0.08)));
    s.answer_at = 1_501;
    s.fixed = Some(1);
    assert_fixed(&run(s), 1, 1_500, true);
}

#[test]
// spec: parent-alerts/measurement-too-late-failure
fn an_unavailable_answer_ends_the_wait_at_once() {
    let mut s = setup(Reply::Unavailable);
    s.fixed = Some(1);
    assert_fixed(&run(s), 1, 1_000, true);
}

#[test]
// spec: parent-alerts/manual-start-level
fn the_fixed_level_is_the_start_when_the_setting_is_off() {
    let mut s = setup(Reply::Nothing);
    s.adapt = false;
    s.fixed = Some(2);
    assert_fixed(&run(s), 2, 0, false);
}
