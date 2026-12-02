//! Room activity as the baby states it in its heartbeat and the parent core reports it
//! (`audio-monitoring` "Room activity measure", "transport" and "calm"). The window arithmetic
//! has unit tests in `noise/activity.rs`; these tests prove what a `Link` pair makes of it.

use crate::common::*;
use guardedsleep_core::link::{LinkEvent, LinkInput};
use serde_json::json;

/// A loud sample level that is below the held-noise alert only when it comes in short bursts.
const BURST_LOUD_MS: u64 = 1_500;
const BURST_QUIET_MS: u64 = 8_500;

fn level(w: &mut World, ms: u64, rms: f64) {
    for _ in 0..(ms / 100) {
        w.advance_by(100, 100);
        w.input(BABY, LinkInput::AudioLevel { rms });
    }
}

/// The hold time the product default has, so bursts below it raise no noise alert.
fn long_hold(w: &mut World) {
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.2,
            hold_ms: 5_000,
        },
    );
}

/// One 10 s round: a loud burst far below the hold time, then quiet.
fn burst_round(w: &mut World) {
    loud(w, BURST_LOUD_MS);
    quiet(w, BURST_QUIET_MS);
}

/// The baby's heartbeats on the wire: send time and whether they state `active`.
fn baby_beats(w: &World) -> Vec<(u64, bool)> {
    w.nodes[BABY]
        .data_sent
        .iter()
        .filter(|(_, m)| m["type"] == "heartbeat")
        .map(|(t, m)| (*t, m["active"] == json!(true)))
        .collect()
}

fn parent_active_beats(w: &World, mark: usize) -> usize {
    w.count_events(PARENT, mark, |e| {
        matches!(e, LinkEvent::PeerHeartbeat { active: true, .. })
    })
}

/// A connected pair whose baby heard `loud_ms` of loud sound, then 12 s of quiet (one heartbeat
/// interval and a little more): did the baby state activity?
fn states_activity_after(loud_ms: u64) -> bool {
    let mut w = World::connected();
    loud(&mut w, loud_ms);
    quiet(&mut w, 12_000);
    baby_beats(&w).iter().any(|(_, active)| *active)
}

#[test]
fn two_knocks_make_no_activity_and_the_heartbeat_has_no_active_field() {
    // spec: audio-monitoring/two-knocks-against-the-cot
    let mut w = World::connected();
    long_hold(&mut w);
    loud(&mut w, 300);
    quiet(&mut w, 20_000);
    loud(&mut w, 300);
    quiet(&mut w, 30_000);
    assert!(!baby_beats(&w).is_empty(), "the baby sent heartbeats");
    assert!(
        w.nodes[BABY]
            .data_sent
            .iter()
            .filter(|(_, m)| m["type"] == "heartbeat")
            .all(|(_, m)| m.get("active").is_none()),
        "an inactive room leaves the field out"
    );
    assert_eq!(parent_active_beats(&w, 0), 0);
}

#[test]
fn six_thousand_ms_of_loud_time_are_active_and_5900_are_not() {
    // spec: audio-monitoring/child-walks-around
    assert!(states_activity_after(6_000), "6 000 ms loud: active");
    assert!(!states_activity_after(5_900), "5 900 ms loud: not active");
}

#[test]
fn activity_ends_when_the_loud_time_ages_out_at_the_latest_after_the_window() {
    // spec: audio-monitoring/room-quiet-again
    let mut w = World::connected();
    let start = w.now;
    loud(&mut w, 6_000);
    let last_loud = w.now;
    quiet(&mut w, 75_000);
    let beats = baby_beats(&w);
    let after_loud = |t: u64| t >= last_loud;
    assert!(
        beats
            .iter()
            .any(|(t, a)| after_loud(*t) && *t < start + 59_000 && *a),
        "still active while the window holds the loud time"
    );
    assert!(
        beats
            .iter()
            .filter(|(t, _)| *t < start + 59_000 && after_loud(*t))
            .all(|(_, a)| *a),
        "no early end: the loud time stays in the window"
    );
    assert!(
        beats
            .iter()
            .filter(|(t, _)| *t >= last_loud + 60_000)
            .all(|(_, a)| !*a),
        "inactive by L + 60 000 ms at the latest"
    );
    assert!(beats.iter().any(|(t, _)| *t >= last_loud + 60_000));
}

#[test]
fn a_threshold_change_counts_from_the_next_sample_and_switches_nothing() {
    // spec: audio-monitoring/threshold-changed
    let mut w = World::connected();
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.5,
            hold_ms: 5_000,
        },
    );
    level(&mut w, 8_000, 0.3);
    quiet(&mut w, 12_000);
    assert!(
        !baby_beats(&w).iter().any(|(_, a)| *a),
        "0.3 is below the threshold: no activity"
    );
    let m = w.mark(PARENT);
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.25,
            hold_ms: 5_000,
        },
    );
    w.advance(12_000);
    assert_eq!(
        parent_active_beats(&w, m),
        0,
        "the change alone switches nothing"
    );
    assert_eq!(noise_alerts(&w), 0, "and raises nothing");
    level(&mut w, 6_000, 0.3);
    quiet(&mut w, 12_000);
    assert!(
        parent_active_beats(&w, m) >= 1,
        "the new threshold counts from the next sample"
    );
}

#[test]
fn samples_ten_seconds_apart_cover_one_second_each() {
    // spec: audio-monitoring/sample-gap-counts-as-quiet-failure
    let mut w = World::connected();
    for _ in 0..6 {
        w.advance(10_000);
        w.input(BABY, LinkInput::AudioLevel { rms: 0.5 });
    }
    // 100 ms + 5 x 1 000 ms = 5 100 ms; uncapped it would be 50 100 ms.
    w.advance(12_000);
    assert!(
        !baby_beats(&w).iter().any(|(_, a)| *a),
        "a gap counts as quiet, not as loud"
    );
}

/// A pair whose baby room is active (bursts) and whose parent then loses the link.
fn active_then_parent_offline() -> (World, usize) {
    let mut w = World::connected();
    long_hold(&mut w);
    for _ in 0..4 {
        burst_round(&mut w);
    }
    assert!(parent_active_beats(&w, 0) >= 1, "precondition: active");
    w.set_net(PARENT, false);
    let mut waited = 0;
    while w.count_events(PARENT, 0, is_link_lost) == 0 && waited < 120_000 {
        burst_round(&mut w);
        waited += 10_000;
    }
    assert_eq!(w.count_events(PARENT, 0, is_link_lost), 1, "link lost");
    let lost_at = w.nodes[PARENT]
        .events
        .iter()
        .position(is_link_lost)
        .expect("link lost event");
    (w, lost_at)
}

/// The `active` flags of the parent's `PeerHeartbeat` events from event index `from` on.
fn parent_beat_flags(w: &World, from: usize) -> Vec<bool> {
    w.nodes[PARENT].events[from..]
        .iter()
        .filter_map(|e| match e {
            LinkEvent::PeerHeartbeat { active, .. } => Some(*active),
            _ => None,
        })
        .collect()
}

/// The room goes on as `room` says while the link is down (no report at all), then the link
/// recovers for `up_ms`; returns the flags of the heartbeats after the recovery.
fn flags_after_recovery(room: fn(&mut World), lost_at: usize, mut w: World) -> Vec<bool> {
    room(&mut w);
    assert!(
        !parent_beat_flags(&w, lost_at).contains(&true),
        "no activity report while the link is down"
    );
    let restored_from = w.nodes[PARENT].events.len();
    w.set_net(PARENT, true);
    room(&mut w);
    parent_beat_flags(&w, restored_from)
}

#[test]
fn no_activity_is_reported_while_down_and_recovery_states_an_active_room_again() {
    // spec: audio-monitoring/activity-ends-with-the-link
    let (w, lost_at) = active_then_parent_offline();
    let flags = flags_after_recovery(|w| (0..4).for_each(|_| burst_round(w)), lost_at, w);
    assert_eq!(flags.first(), Some(&true), "the room as it is");
}

#[test]
fn the_first_heartbeat_after_recovery_is_quiet_when_the_room_calmed_down() {
    // spec: audio-monitoring/activity-ends-with-the-link
    let (w, lost_at) = active_then_parent_offline();
    let flags = flags_after_recovery(|w| quiet(w, 70_000), lost_at, w);
    assert_eq!(
        flags.first(),
        Some(&false),
        "the baby's current state, not the old one"
    );
}

#[test]
fn a_parent_heartbeat_with_active_changes_nothing_on_the_baby() {
    // spec: audio-monitoring/parent-heartbeat-with-active-is-ignored-failure
    let mut w = World::connected();
    quiet(&mut w, 2_000);
    let m = w.mark(BABY);
    w.inject_data(
        BABY,
        &json!({"type":"heartbeat","v":3,"t":1,"seq":77,"active":true}).to_string(),
    );
    quiet(&mut w, 30_000);
    assert!(
        w.events_since(BABY, m)
            .iter()
            .all(|e| !matches!(e, LinkEvent::PeerHeartbeat { .. })),
        "the baby reports nothing of it: {:?}",
        w.events_since(BABY, m)
    );
    assert!(
        baby_beats(&w).iter().all(|(_, active)| !*active),
        "the baby's own heartbeats do not take it over"
    );
    assert_eq!(parent_active_beats(&w, 0), 0);
}

#[test]
fn ten_minutes_of_activity_start_no_alarm_and_leave_no_missed_event() {
    // spec: audio-monitoring/activity-is-no-alarm
    let mut w = World::connected();
    long_hold(&mut w);
    w.input(
        PARENT,
        LinkInput::SetNoiseEscalation {
            after_ms: Some(60_000),
        },
    );
    let m = w.mark(PARENT);
    for _ in 0..60 {
        burst_round(&mut w);
    }
    assert!(parent_active_beats(&w, m) >= 1, "precondition: active");
    // An outage while the room stays active: the report of what was missed counts no event.
    w.set_net(BABY, false);
    for _ in 0..4 {
        burst_round(&mut w);
    }
    w.set_net(BABY, true);
    for _ in 0..4 {
        burst_round(&mut w);
    }
    let events = w.events_since(PARENT, m);
    assert!(
        !events.iter().any(|e| matches!(
            e,
            LinkEvent::NoiseAlert { .. } | LinkEvent::NoiseEscalated { .. }
        )),
        "no noise event, no escalation"
    );
    let missed = events.iter().find_map(|e| match e {
        LinkEvent::MissedEvents { count, .. } => Some(*count),
        _ => None,
    });
    assert_eq!(
        missed.unwrap_or(0),
        0,
        "the missed-events count is unchanged"
    );
}
