//! What covers a noise event during the after-talk listen (`talk-then-listen`): a test alert is
//! never covered, and a cover that drops restarts nothing for an event the parent has reacted to.

use super::alert_sequence::{NOW, Run};
use super::common::*;
use crate::link::*;

// scenario: a test alert during the after-talk listen plays like one without a listen
#[test]
fn a_test_alert_started_during_the_after_talk_listen_is_not_covered_and_plays() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.l.arm_after_listen_for_test(60_000);
    r.advance_to(999);
    let mut out = Vec::new();
    clocked(&mut r.l, at(1_000)).on_peer_message(alert_message(at(1_000), true), &mut out);
    r.timeline
        .extend(events(out).into_iter().map(|e| (1_000, e)));
    let covered = r.l.watch.event.as_ref().map(|e| e.talk_covered);
    assert_eq!(covered, Some(false), "a test is never covered");
    r.advance_to(11_000);
    assert!(
        r.timeline
            .iter()
            .any(|(_, e)| matches!(e, LinkEvent::NoiseAlertStarted { test: true, .. })),
        "the test announces its alert: {:?}",
        r.timeline
    );
    assert!(!r.tones().is_empty(), "the test plays its tone");
}

// scenario: a reacted event is not restarted when the cover drops
#[test]
fn a_reacted_event_keeps_its_state_and_announces_nothing_when_the_cover_drops() {
    let mut r = Run::after_settings(&[(NOW, NOW)]);
    r.advance_to(4_000);
    // The parent talked (cover) and then claimed the event (reaction) during the listen.
    if let Some(e) = r.l.watch.event.as_mut() {
        e.talk_covered = true;
        e.acked = true;
    }
    let started = r.l.watch.event.as_ref().map(|e| e.started);
    let mut out = Vec::new();
    clocked(&mut r.l, at(5_000)).drop_talk_cover(&mut out);
    let seen = events(out);
    assert!(seen.is_empty(), "nothing restarts: {seen:?}");
    let e = r.l.watch.event.as_ref();
    assert_eq!(e.map(|e| e.started), started, "the start time is kept");
    assert_eq!(e.map(|e| e.start_pending), Some(false));
    assert_eq!(e.map(|e| e.talk_covered), Some(false));
}

// scenario: a test event the cover drops from is not restarted either
#[test]
fn a_test_event_is_not_restarted_when_the_cover_drops() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.advance_to(999);
    let mut out = Vec::new();
    clocked(&mut r.l, at(1_000)).on_peer_message(alert_message(at(1_000), true), &mut out);
    // A press covers the running test, and the talk ends again.
    if let Some(e) = r.l.watch.event.as_mut() {
        e.talk_covered = true;
    }
    let mut out = Vec::new();
    clocked(&mut r.l, at(2_000)).drop_talk_cover(&mut out);
    let seen = events(out);
    assert!(
        !seen
            .iter()
            .any(|e| matches!(e, LinkEvent::NoiseAlertStarted { .. })),
        "no new start for a test: {seen:?}"
    );
    assert_eq!(
        r.l.watch.event.as_ref().map(|e| e.start_pending),
        Some(false)
    );
}
