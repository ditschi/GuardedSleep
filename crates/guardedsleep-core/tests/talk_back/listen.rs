//! The one Listen (`one-quiet-rule` D3): a single core timer of 60 s with "+1 min" and Stop, a
//! talk release starts the same Listen, a refused talk starts nothing.

use crate::common::*;
use crate::support::*;
use guardedsleep_core::link::{LinkEvent, LinkInput};

const LISTEN_MS: u64 = 60_000;

fn listen_off(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::ListenChanged { enabled: false })
}

/// The ends the parent core announced since `mark`, as offsets from `base`.
fn ends_since(w: &World, mark: usize, base: u64) -> Vec<u64> {
    w.events_since(PARENT, mark)
        .iter()
        .filter_map(|e| match e {
            LinkEvent::ListenUntil { until_ms } => Some(until_ms.saturating_sub(base)),
            _ => None,
        })
        .collect()
}

fn talk_and_release(w: &mut World, hold_ms: u64) {
    start_talk(w, 0.01);
    level(w, hold_ms, 0.01, Some(0.3));
    release(w);
}

fn start_listen(w: &mut World) -> u64 {
    let at = w.now;
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    at
}

// spec: audio-monitoring/forgotten-open-microphone
#[test]
fn a_listen_ends_silently_at_60_s_by_the_core() {
    let mut w = talk_world();
    let mark = w.mark(PARENT);
    let start = start_listen(&mut w);
    assert_eq!(ends_since(&w, mark, start), vec![LISTEN_MS]);
    room(&mut w, 59_000, 0.01);
    assert_eq!(w.count_events(PARENT, mark, listen_off), 0, "open at 59 s");
    room(&mut w, 2_000, 0.01);
    assert_eq!(w.count_events(PARENT, mark, listen_off), 1, "off at 61 s");
    assert_eq!(
        data(&w, PARENT, "listen").last().unwrap().1["enabled"],
        false
    );
    assert_eq!(
        w.count_events(BABY, 0, listen_off),
        1,
        "the baby is told too"
    );
}

// spec: audio-monitoring/forgotten-open-microphone
#[test]
fn plus_one_minute_adds_60_s_without_a_cap() {
    let mut w = talk_world();
    let mark = w.mark(PARENT);
    let start = start_listen(&mut w);
    for _ in 0..4 {
        w.input(PARENT, LinkInput::ExtendListen);
    }
    assert_eq!(
        ends_since(&w, mark, start),
        vec![60_000, 120_000, 180_000, 240_000, 300_000]
    );
    room(&mut w, 299_000, 0.01);
    assert_eq!(w.count_events(PARENT, mark, listen_off), 0);
    room(&mut w, 2_000, 0.01);
    assert_eq!(w.count_events(PARENT, mark, listen_off), 1);
}

// spec: audio-monitoring/forgotten-open-microphone
#[test]
fn a_resume_after_a_short_outage_uses_the_remaining_time() {
    let mut w = talk_world();
    let mark = w.mark(PARENT);
    start_listen(&mut w);
    room(&mut w, 20_000, 0.01);
    w.set_net(PARENT, false);
    room(&mut w, 10_000, 0.01);
    w.set_net(PARENT, true);
    room(&mut w, 25_000, 0.01);
    assert_eq!(
        w.state(PARENT),
        guardedsleep_core::link::LinkState::Connected
    );
    // 55 s after the start: still running. It ends 60 s after the start, not 60 s after the
    // reconnect.
    assert_eq!(w.count_events(PARENT, mark, listen_off), 0);
    room(&mut w, 8_000, 0.01);
    assert_eq!(
        w.count_events(PARENT, mark, listen_off),
        1,
        "ended at ~60 s from the start"
    );
}

// spec: talk-back/hold-5-s-without-an-alert
// spec: talk-back/reaction-after-the-talk
#[test]
fn a_talk_of_5_s_without_an_alert_starts_a_listen_of_60_s() {
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    level(&mut w, 5_000, 0.01, Some(0.3));
    let mark = w.mark(PARENT);
    let at = w.now;
    release(&mut w);
    assert_eq!(ends_since(&w, mark, at), vec![LISTEN_MS]);
    // No cooldown: the parent can talk again once the baby has drained and released the mic.
    room(&mut w, 2_500, 0.01);
    let mark = w.mark(PARENT);
    press(&mut w);
    level(&mut w, 700, 0.01, None);
    assert!(
        denied(&w).is_empty(),
        "{:?}",
        &w.nodes[PARENT].events[mark..]
    );
}

/// Press, speak for `ms` over a room at `room_level`, release; returns the release time.
fn hold_and_release(w: &mut World, room_level: f64, ms: u64) -> u64 {
    start_talk(w, room_level);
    level(w, ms, room_level, Some(0.3));
    let at = w.now;
    release(w);
    at
}

// spec: talk-back/hold-12-s-during-an-alert
#[test]
fn a_talk_of_12_s_during_an_alert_leaves_the_alert_going_and_starts_a_listen() {
    let mut w = talk_world();
    // Long enough for the alert to be running, tone 0 done, before the press.
    room(&mut w, 10_000, 0.6);
    let mark = w.mark(PARENT);
    let at = hold_and_release(&mut w, 0.6, 12_000);
    assert_eq!(ends_since(&w, mark, at), vec![LISTEN_MS]);
    // The talk does not acknowledge the event: nothing restarts the alert at step 0 afterwards.
    let after = w.mark(PARENT);
    room(&mut w, 70_000, 0.6);
    let restarted = w.events_since(PARENT, after).iter().any(|e| {
        matches!(
            e,
            LinkEvent::NoiseAlertStarted { .. } | LinkEvent::AlertToneDue { index: 0, .. }
        )
    });
    assert!(!restarted, "{:?}", w.events_since(PARENT, after));
}

// spec: talk-back/refused-talk-starts-no-listen-failure
#[test]
fn a_refused_talk_starts_no_listen_and_leaves_the_alert_alone() {
    let mut w = talk_world();
    full_talks(&mut w, 3);
    room(&mut w, 61_000, 0.01);
    room(&mut w, 20_000, 0.6);
    let mark = w.mark(PARENT);
    let sent = data(&w, PARENT, "listen").len();
    press(&mut w);
    room(&mut w, 1_000, 0.6);
    assert!(!denied(&w).is_empty(), "the talk is refused");
    release(&mut w);
    room(&mut w, 5_000, 0.6);
    assert!(
        ends_since(&w, mark, 0).is_empty(),
        "no Listen end announced"
    );
    assert_eq!(data(&w, PARENT, "listen").len(), sent, "no listen message");
    let restarted = w
        .events_since(PARENT, mark)
        .iter()
        .any(|e| matches!(e, LinkEvent::AlertToneDue { index: 0, .. }));
    assert!(!restarted, "a refused talk does not restart the alert");
}

// spec: talk-back/parent-was-listening
#[test]
fn a_parent_who_was_listening_keeps_listening_after_the_talk() {
    let mut w = talk_world();
    let begin = start_listen(&mut w);
    room(&mut w, 10_000, 0.01);
    let mark = w.mark(PARENT);
    talk_and_release(&mut w, 10_000);
    let release_at = w.now;
    assert_eq!(
        ends_since(&w, mark, begin).last().copied(),
        Some(release_at - begin + LISTEN_MS)
    );
    assert_eq!(
        data(&w, PARENT, "listen").last().unwrap().1["enabled"],
        true
    );
}

// spec: talk-back/release-near-the-end-of-a-listen
#[test]
fn a_release_near_the_end_of_a_listen_moves_the_end_to_release_plus_60_s() {
    let mut w = talk_world();
    let begin = start_listen(&mut w);
    room(&mut w, 40_000, 0.01);
    let mark = w.mark(PARENT);
    let at = hold_and_release(&mut w, 0.01, 9_000);
    assert_eq!(
        ends_since(&w, mark, begin).last().copied(),
        Some(at - begin + LISTEN_MS)
    );
}

// spec: talk-back/release-far-from-the-end-of-a-listen
#[test]
fn a_release_far_from_the_end_of_a_listen_keeps_the_end() {
    let mut w = talk_world();
    let begin = start_listen(&mut w);
    for _ in 0..4 {
        w.input(PARENT, LinkInput::ExtendListen);
    }
    room(&mut w, 10_000, 0.01);
    let mark = w.mark(PARENT);
    start_talk(&mut w, 0.01);
    level(&mut w, 9_000, 0.01, Some(0.3));
    release(&mut w);
    assert_eq!(ends_since(&w, mark, begin).last().copied(), Some(300_000));
}
