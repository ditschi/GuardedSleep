//! The after-talk listen of the parent (`talk-then-listen` slice 3): 60 s from every release, a
//! restart after a re-press, an untouched deliberate listen, one end event, Stop at once.

use crate::common::*;
use crate::support::*;
use guardedsleep_core::link::{LinkEvent, LinkInput};

fn listen_off(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::ListenChanged { enabled: false })
}

fn listen_ended(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::AfterTalkListenEnded)
}

/// A talk of `hold_ms` that is released; the listen has started at that moment.
fn talk_and_release(w: &mut World, hold_ms: u64) {
    start_talk(w, 0.01);
    level(w, hold_ms, 0.01, Some(0.3));
    release(w);
}

/// Asserts that the listen (the off message and the end event) comes in the 60 s window.
fn assert_ends_at_sixty_seconds(w: &mut World) {
    let before = w.mark(PARENT);
    room(w, 59_000, 0.01);
    assert_eq!(
        w.count_events(PARENT, before, listen_off),
        0,
        "still listening at 59 s"
    );
    assert_eq!(w.count_events(PARENT, before, listen_ended), 0);
    room(w, 2_000, 0.01);
    assert_eq!(w.count_events(PARENT, before, listen_off), 1);
    assert_eq!(
        w.count_events(PARENT, before, listen_ended),
        1,
        "one end event"
    );
    assert_eq!(
        data(w, PARENT, "listen").last().unwrap().1["enabled"],
        false
    );
}

// spec: talk-back/reaction-after-the-talk
// spec: talk-back/hold-5-s
#[test]
fn a_talk_of_five_seconds_is_followed_by_sixty_seconds_of_listening() {
    let mut w = talk_world();
    talk_and_release(&mut w, 5_000);
    assert_ends_at_sixty_seconds(&mut w);
}

// spec: talk-back/hold-12-s
#[test]
fn a_talk_of_twelve_seconds_is_followed_by_sixty_seconds_of_listening() {
    let mut w = talk_world();
    talk_and_release(&mut w, 12_000);
    assert_ends_at_sixty_seconds(&mut w);
}

// spec: talk-back/talk-again-while-listening
#[test]
fn a_press_during_the_listen_and_its_release_restart_the_sixty_seconds() {
    let mut w = talk_world();
    talk_and_release(&mut w, 5_000);
    room(&mut w, 20_000, 0.01);
    talk_and_release(&mut w, 3_000);
    assert_ends_at_sixty_seconds(&mut w);
}

// spec: talk-back/parent-was-already-listening
#[test]
fn a_deliberate_listen_before_the_talk_has_no_countdown_and_no_end_event() {
    let mut w = talk_world();
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    talk_and_release(&mut w, 5_000);
    let before = w.mark(PARENT);
    room(&mut w, 100_000, 0.01);
    assert_eq!(w.count_events(PARENT, before, listen_off), 0);
    assert_eq!(w.count_events(PARENT, before, listen_ended), 0);
    assert_eq!(
        data(&w, PARENT, "listen").last().unwrap().1["enabled"],
        true
    );
}

// spec: talk-back/stop-the-after-talk-listen
#[test]
fn stop_ends_the_listen_at_once_and_no_end_event_follows() {
    let mut w = talk_world();
    talk_and_release(&mut w, 5_000);
    room(&mut w, 10_000, 0.01);
    let before = w.mark(PARENT);
    w.input(PARENT, LinkInput::SetListen { enabled: false });
    assert_eq!(
        data(&w, PARENT, "listen").last().unwrap().1["enabled"],
        false
    );
    room(&mut w, 70_000, 0.01);
    assert_eq!(
        w.count_events(PARENT, before, listen_ended),
        0,
        "Stop is not an expiry"
    );
}

// spec: talk-back/talk-again-while-listening
#[test]
fn every_release_announces_the_end_of_the_window_on_the_core_clock() {
    let mut w = talk_world();
    let started = |e: &LinkEvent| match e {
        LinkEvent::AfterTalkListenStarted { until_ms } => Some(*until_ms),
        _ => None,
    };
    let ends =
        |w: &World| -> Vec<u64> { w.nodes[PARENT].events.iter().filter_map(started).collect() };
    talk_and_release(&mut w, 5_000);
    assert_eq!(ends(&w), vec![w.now + 60_000]);
    room(&mut w, 20_000, 0.01);
    talk_and_release(&mut w, 3_000);
    assert_eq!(ends(&w).len(), 2);
    assert_eq!(ends(&w)[1], w.now + 60_000);
}

// ---- the after-talk listen does not acknowledge (`talk-then-listen` slice 5) ----------------

/// The alert chain of the parent: tone and volume step events from `mark` on.
fn chain_events(w: &World, mark: usize) -> Vec<LinkEvent> {
    w.nodes[PARENT].events[mark..]
        .iter()
        .filter(|e| {
            matches!(
                e,
                LinkEvent::AlertToneDue { .. } | LinkEvent::AlertVolumeStep { .. }
            )
        })
        .cloned()
        .collect()
}

/// A cry starts, the parent talks 5 s and releases: the after-talk listen runs.
fn cry_then_talk_and_release(w: &mut World) {
    level(w, 1_000, 0.6, None);
    assert_eq!(noise_alerts(w), 1, "the cry raises one alert");
    start_talk(w, 0.6);
    level(w, 5_000, 0.6, Some(0.3));
    release(w);
}

// spec: talk-back/cry-ends-during-the-after-talk-listen
#[test]
fn a_cry_that_ends_during_the_after_talk_listen_starts_no_alert_when_the_listen_ends() {
    let mut w = talk_world();
    cry_then_talk_and_release(&mut w);
    // The child cries on for 30 s of the listen, then stops for good.
    room(&mut w, 30_000, 0.6);
    let mark = w.mark(PARENT);
    room(&mut w, 31_000, 0.01);
    assert_eq!(
        w.count_events(PARENT, mark, listen_ended),
        1,
        "listen ended"
    );
    // The event is still alive but not loud: the normal chain stays frozen.
    room(&mut w, 20_000, 0.01);
    assert!(
        chain_events(&w, mark).is_empty(),
        "no alert chain: {:?}",
        chain_events(&w, mark)
    );
    // The same event, loud again: the normal path starts the chain.
    room(&mut w, 2_000, 0.6);
    assert!(
        !chain_events(&w, mark).is_empty(),
        "the chain starts when the child is loud again"
    );
    // The alert is announced as a fresh start, once, before its first tone.
    let events = &w.nodes[PARENT].events[mark..];
    let started: Vec<usize> = (0..events.len())
        .filter(|i| matches!(events[*i], LinkEvent::NoiseAlertStarted { .. }))
        .collect();
    let first_tone = events
        .iter()
        .position(|e| matches!(e, LinkEvent::AlertToneDue { .. }))
        .expect("a tone");
    assert_eq!(started.len(), 1, "announced once: {events:?}");
    assert!(started[0] < first_tone, "before the first tone: {events:?}");
}

// spec: talk-back/stop-while-the-cry-goes-on
#[test]
fn stop_during_the_after_talk_listen_starts_the_alert_chain_at_once_from_step_zero() {
    let mut w = talk_world();
    cry_then_talk_and_release(&mut w);
    room(&mut w, 10_000, 0.6);
    let mark = w.mark(PARENT);
    w.input(PARENT, LinkInput::SetListen { enabled: false });
    // Within a second of Stop (the chain starts at once, not at the end of the 60 s).
    room(&mut w, 1_000, 0.6);
    let chain = chain_events(&w, mark);
    assert!(
        chain.iter().any(|e| matches!(
            e,
            LinkEvent::AlertToneDue { index: 0, .. } | LinkEvent::AlertVolumeStep { index: 0, .. }
        )),
        "the chain starts from step 0 at once: {:?}",
        &w.nodes[PARENT].events[mark..]
    );
}

// spec: parent-alerts/listen-before-the-delayed-sound
#[test]
fn a_deliberate_listen_still_acknowledges_the_running_event() {
    let mut w = talk_world();
    level(&mut w, 1_000, 0.6, None);
    assert_eq!(noise_alerts(&w), 1);
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    let mark = w.mark(PARENT);
    room(&mut w, 1_000, 0.6);
    level(&mut w, 60_000, 0.6, None);
    assert!(
        chain_events(&w, mark).is_empty(),
        "{:?}",
        chain_events(&w, mark)
    );
}

// spec: talk-back/keep-listening
#[test]
fn keep_listening_in_the_after_talk_window_is_a_deliberate_listen_that_acknowledges() {
    let mut w = talk_world();
    cry_then_talk_and_release(&mut w);
    room(&mut w, 10_000, 0.6);
    // The platforms send SetListen(true) while the after-talk listen is already on.
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    let mark = w.mark(PARENT);
    room(&mut w, 120_000, 0.6);
    assert!(
        chain_events(&w, mark).is_empty(),
        "no chain: {:?}",
        chain_events(&w, mark)
    );
    assert_eq!(
        w.count_events(PARENT, mark, listen_ended),
        0,
        "no end event"
    );
    assert_eq!(
        w.count_events(PARENT, mark, listen_off),
        0,
        "still listening"
    );
}

/// The `LowBattery` events the parent got from the baby's battery reports.
fn low_battery_events(w: &World) -> Vec<(u8, bool)> {
    w.nodes[PARENT]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::LowBattery { pct, critical } => Some((*pct, *critical)),
            _ => None,
        })
        .collect()
}

fn battery_status(pct: u8) -> guardedsleep_core::protocol::DeviceStatus {
    guardedsleep_core::protocol::DeviceStatus {
        battery_pct: Some(pct),
        charging: Some(false),
        ..Default::default()
    }
}

// spec: talk-back/battery-warning-during-the-after-talk-listen
#[test]
fn a_battery_warning_during_the_after_talk_listen_is_raised_as_without_a_listen() {
    let mut w = talk_world();
    talk_and_release(&mut w, 5_000);
    room(&mut w, 10_000, 0.01);
    assert!(
        w.nodes[PARENT]
            .events
            .iter()
            .any(|e| matches!(e, LinkEvent::AfterTalkListenStarted { .. })),
        "the after-talk listen runs"
    );
    assert_eq!(w.count_events(PARENT, 0, listen_ended), 0);
    w.status_input(BABY, battery_status(10));
    w.status_input(BABY, battery_status(0));
    assert_eq!(low_battery_events(&w), vec![(10, false), (0, true)]);
}
