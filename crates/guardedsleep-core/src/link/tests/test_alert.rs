//! The test alert (`rework-noise-alerting`, requirement "Test alert"): an ordinary noise event
//! with every delay and volume step interval compressed to `TEST_COMPRESS_MS`, labelled as a
//! test, with no playback on the baby. Red until task 5.5 green.

use super::alert_sequence::{AFTER_60, NOW, Run};
use super::common::*;
use crate::link::constants::TEST_COMPRESS_MS;
use crate::link::*;
use crate::protocol::DataMessage;

/// The test alert of the baby reaches the parent at `now` (the baby injected a digital event).
fn test_alert_at(r: &mut Run, now: u64) {
    r.advance_to(now.saturating_sub(1));
    let mut out = Vec::new();
    clocked(&mut r.l, at(now)).on_peer_message(alert_message(at(now), true), &mut out);
    r.timeline.extend(events(out).into_iter().map(|e| (now, e)));
}

fn count(r: &Run, pick: impl Fn(&LinkEvent) -> bool) -> usize {
    r.timeline.iter().filter(|(_, e)| pick(e)).count()
}

#[test]
// spec: parent-alerts/test-before-going-to-bed
fn the_parent_runs_the_full_alert_marked_as_a_test() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    test_alert_at(&mut r, 0);
    r.advance_to(10_000);
    assert_eq!(
        count(&r, |e| matches!(e, LinkEvent::NoiseAlertStarted { .. })),
        1,
        "the test starts an event: {:?}",
        r.alert_events()
    );
    assert!(
        r.timeline
            .iter()
            .any(|(_, e)| matches!(e, LinkEvent::NoiseAlert { probe: true, event_id, .. } if *event_id != 0)),
        "the alert is labelled as a test and carries the event: {:?}",
        r.alert_events()
    );
    assert!(
        r.channels_due().contains(&(0, AlertChannel::Sound)),
        "{:?}",
        r.alert_events()
    );
    assert!(!r.tones().is_empty(), "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/test-before-going-to-bed
fn the_baby_phone_stays_silent_during_a_test() {
    let (mut baby, _) = started(Role::Baby);
    let mut out = Vec::new();
    clocked(&mut baby, at(1_000)).on_peer_message(DataMessage::ProbeTest { t: 1_000.0 }, &mut out);
    // The digital alert and the probe tone for the parent's audio go out; nothing plays on the
    // baby phone (no talk playback, no chime, no quiet mode). The microphone path opens only for a
    // trusted link, and only for the tone window (`link_pair`, "probe tone only").
    assert!(
        out.iter()
            .any(|a| matches!(a, LinkAction::ProbeTone { .. })),
        "the tone goes into the parent's audio: {out:?}"
    );
    assert!(
        !out.iter().any(|a| matches!(
            a,
            LinkAction::SetTalkPlayback { .. }
                | LinkAction::PlayTalkChime { .. }
                | LinkAction::ApplyQuiet
        )),
        "the baby plays nothing: {out:?}"
    );
}

#[test]
// spec: parent-alerts/test-does-not-count-as-noise
fn a_test_in_a_quiet_room_raises_no_noise_event_and_keeps_the_room_level() {
    let (mut baby, _) = started(Role::Baby);
    baby.handle(500, LinkInput::AudioLevel { rms: 0.01 });
    let mut out = Vec::new();
    clocked(&mut baby, at(1_000)).on_peer_message(DataMessage::ProbeTest { t: 1_000.0 }, &mut out);
    // The probe tone is written after the level is measured, so the gate never sees it.
    assert!(!baby.audio.noise_streaming, "a test is no loud room");
    assert!(
        baby.audio.gate.last_rms() < 0.05,
        "the room level stays: {}",
        baby.audio.gate.last_rms()
    );
}

#[test]
// spec: parent-alerts/test-with-a-vibrate-only-setting
fn a_test_in_the_discreet_style_vibrates_without_a_tone_or_audio() {
    let off = ChannelPlan {
        on: false,
        delay_ms: 0,
    };
    let mut r = Run::quiet(&[(NOW, off)]);
    test_alert_at(&mut r, 0);
    r.advance_to(30_000);
    assert!(
        r.channels_due().contains(&(0, AlertChannel::Vibration)),
        "{:?}",
        r.alert_events()
    );
    assert!(r.tones().is_empty(), "{:?}", r.alert_events());
    assert!(r.steps().is_empty(), "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/test-compresses-the-delays
fn the_tone_comes_after_three_seconds_and_the_test_ends_within_thirty() {
    // "Vibrate first": the sound is due after 1 min, compressed to the test step.
    let mut r = Run::quiet(&[(NOW, AFTER_60)]);
    test_alert_at(&mut r, 0);
    r.advance_to(30_000);
    assert_eq!(
        r.tones().first(),
        Some(&(TEST_COMPRESS_MS, 0)),
        "{:?}",
        r.alert_events()
    );
    let ended = r
        .timeline
        .iter()
        .find(|(_, e)| matches!(e, LinkEvent::NoiseEnded { .. }))
        .map(|(t, _)| *t);
    assert!(
        ended.is_some_and(|t| t <= 30_000),
        "ended at {ended:?}: {:?}",
        r.alert_events()
    );
}

/// The setting with a delay of `ms` on the sound channel and vibration at once.
fn sound_after(ms: u64) -> (ChannelPlan, ChannelPlan) {
    (
        NOW,
        ChannelPlan {
            on: true,
            delay_ms: ms,
        },
    )
}

#[test]
// spec: parent-alerts/test-compresses-the-delays
fn a_delay_of_thirty_seconds_compresses_like_one_of_sixty() {
    let mut r = Run::quiet(&[sound_after(30_000)]);
    test_alert_at(&mut r, 0);
    r.advance_to(2_999);
    assert!(r.tones().is_empty(), "{:?}", r.alert_events());
    r.advance_to(3_000);
    assert_eq!(r.tones(), vec![(3_000, 0)], "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/test-compresses-the-delays
fn the_volume_steps_come_every_three_seconds_and_the_test_ends_at_eighteen() {
    let mut r = Run::quiet(&[(NOW, AFTER_60)]);
    test_alert_at(&mut r, 0);
    r.advance_to(30_000);
    // Sound starts at 3 s; the first step follows the 2 s tone, then one step per interval.
    r.assert_steps(&[(5_000, 0), (6_000, 1), (9_000, 2), (12_000, 3), (15_000, 4)]);
    let ended: Vec<u64> = r
        .timeline
        .iter()
        .filter(|(_, e)| matches!(e, LinkEvent::NoiseEnded { .. }))
        .map(|(t, _)| *t)
        .collect();
    assert_eq!(ended, vec![18_000]);
}

#[test]
// spec: parent-alerts/test-compresses-the-delays
fn a_delay_of_zero_stays_zero_in_a_test() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    test_alert_at(&mut r, 0);
    assert_eq!(
        r.channels_due(),
        vec![(0, AlertChannel::Vibration), (0, AlertChannel::Sound)]
    );
    assert_eq!(r.tones(), vec![(0, 0)]);
}

#[test]
// spec: parent-alerts/test-before-going-to-bed
fn a_test_event_is_marked_and_a_real_one_is_not() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    test_alert_at(&mut r, 0);
    assert!(r.timeline.iter().any(|(_, e)| matches!(
        e,
        LinkEvent::NoiseAlertStarted {
            test: true,
            soft: false,
            ..
        }
    )));
    let mut real = Run::new(NOW, NOW);
    real.advance_to(1_000);
    assert!(
        real.timeline
            .iter()
            .any(|(_, e)| matches!(e, LinkEvent::NoiseAlertStarted { test: false, .. }))
    );
}

#[test]
// spec: parent-alerts/test-before-going-to-bed
fn listening_ends_the_test_at_once_as_a_reaction() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    test_alert_at(&mut r, 0);
    r.input_at(at(1_000), LinkInput::SetListen { enabled: true });
    let ended = r.timeline.iter().find_map(|(t, e)| match e {
        LinkEvent::NoiseEnded { reacted, .. } => Some((*t, *reacted)),
        _ => None,
    });
    assert_eq!(ended, Some((1_000, true)), "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/test-before-going-to-bed
fn a_pause_during_a_test_ends_it_and_starts_no_real_pause() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    test_alert_at(&mut r, 0);
    r.input_at(
        at(1_000),
        LinkInput::StartPause {
            duration_ms: 600_000,
            undo_extended: false,
        },
    );
    let ended = r
        .timeline
        .iter()
        .any(|(t, e)| *t == 1_000 && matches!(e, LinkEvent::NoiseEnded { reacted: true, .. }));
    assert!(ended, "{:?}", r.alert_events());
    assert!(
        !r.timeline
            .iter()
            .any(|(_, e)| matches!(e, LinkEvent::PauseStarted { .. })),
        "no real pause"
    );
    assert!(!r.l.pause_active());
}

#[test]
// spec: parent-alerts/test-before-going-to-bed
fn a_real_event_during_a_test_replaces_the_test() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    test_alert_at(&mut r, 0);
    r.noise_alert_at(at(2_000));
    let starts: Vec<bool> = r
        .timeline
        .iter()
        .filter_map(|(_, e)| match e {
            LinkEvent::NoiseAlertStarted { test, .. } => Some(*test),
            _ => None,
        })
        .collect();
    assert_eq!(starts, vec![true, false], "{:?}", r.alert_events());
    assert!(
        r.timeline
            .iter()
            .any(|(t, e)| *t == 2_000 && matches!(e, LinkEvent::NoiseEnded { event_id: 1, .. }))
    );
}

#[test]
// spec: parent-alerts/test-before-going-to-bed
fn a_test_during_a_real_event_does_not_start_one() {
    let mut r = Run::new(NOW, NOW);
    r.advance_to(1_000);
    test_alert_at(&mut r, 2_000);
    assert_eq!(
        count(&r, |e| matches!(e, LinkEvent::NoiseAlertStarted { .. })),
        1
    );
}

#[test]
fn a_second_test_replaces_the_running_test() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    test_alert_at(&mut r, 0);
    test_alert_at(&mut r, 1_000);
    assert_eq!(
        count(&r, |e| matches!(e, LinkEvent::NoiseAlertStarted { .. })),
        2,
        "{:?}",
        r.alert_events()
    );
}
