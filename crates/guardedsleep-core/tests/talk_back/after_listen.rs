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
