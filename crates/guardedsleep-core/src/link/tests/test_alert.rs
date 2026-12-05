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
    assert!(
        !out.iter()
            .any(|a| matches!(a, LinkAction::SendProbeTone { .. })),
        "the baby plays nothing: {out:?}"
    );
}

#[test]
// spec: parent-alerts/test-in-discreet-style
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
