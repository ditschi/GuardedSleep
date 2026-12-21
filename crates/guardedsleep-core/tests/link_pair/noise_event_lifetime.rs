//! How long a noise event lives: the quiet boundary, loud heartbeats, the end of a pause.

use crate::common::*;
use guardedsleep_core::link::{LinkEvent, LinkInput};
use serde_json::json;

fn alerts_started(w: &World, m: usize) -> usize {
    w.count_events(PARENT, m, |e| {
        matches!(e, LinkEvent::NoiseAlertStarted { .. })
    })
}

fn events_ended(w: &World, m: usize) -> usize {
    w.count_events(PARENT, m, |e| matches!(e, LinkEvent::NoiseEnded { .. }))
}

#[test]
fn a_new_event_after_two_quiet_minutes_starts_a_new_alert() {
    // spec: link-supervision/new-event-after-quiet
    let mut w = World::connected();
    let m = w.mark(PARENT);
    loud(&mut w, 40_000);
    assert_eq!(alerts_started(&w, m), 1, "the first event alerts");
    quiet(&mut w, 130_000);
    let m2 = w.mark(PARENT);
    loud(&mut w, 20_000);
    assert_eq!(alerts_started(&w, m2), 1, "the new event alerts again");
}

/// A pause, the baby's gate loud through the bursts of crying, the pause ends while a heartbeat
/// falls into a breath between bursts (low level). Returns the alerts started after the pause.
fn alerts_when_the_pause_ends_in_a_breath(gate_loud: bool) -> usize {
    let mut w = World::connected();
    pause_for(&mut w);
    loud(&mut w, 1_000);
    assert_eq!(noise_alerts(&w), 1, "the paused alert reached the parent");
    // Bursts every minute keep the event alive through the 10 minutes of Quiet.
    for _ in 0..9 {
        quiet(&mut w, 59_000);
        loud(&mut w, 1_000);
    }
    quiet(&mut w, 54_000);
    w.inject_data(
        PARENT,
        &json!({"type":"heartbeat","v":3,"t":1,"seq":99,"rms":0.01,"loud":gate_loud}).to_string(),
    );
    let m = w.mark(PARENT);
    quiet(&mut w, 15_000);
    alerts_started(&w, m)
}

#[test]
fn a_pause_that_ends_in_a_breath_of_loud_crying_still_alerts() {
    // The gate is loud in the heartbeat although its level fell below the threshold.
    assert_eq!(alerts_when_the_pause_ends_in_a_breath(true), 1);
    // Control: the same heartbeat without a loud gate does not keep the event alive.
    assert_eq!(alerts_when_the_pause_ends_in_a_breath(false), 0);
}

#[test]
fn the_baby_states_its_loud_gate_in_the_heartbeat() {
    let mut w = World::connected();
    let loud_beats = |w: &World| {
        w.nodes[BABY]
            .data_sent
            .iter()
            .filter(|(_, m)| m["type"] == "heartbeat" && m["loud"] == json!(true))
            .count()
    };
    quiet(&mut w, 12_000);
    assert_eq!(loud_beats(&w), 0, "absent while the gate is quiet");
    assert!(
        w.nodes[BABY]
            .data_sent
            .iter()
            .any(|(_, m)| m["type"] == "heartbeat")
    );
    loud(&mut w, 12_000);
    assert!(loud_beats(&w) >= 1);
}

/// A noise alert as the baby's data channel delivers it, at the world's current time.
fn inject_noise_alert(w: &mut World) {
    let alert = json!({"type":"noise_alert","v":3,"rms":0.5,"t":1}).to_string();
    w.inject_data(PARENT, &alert);
}

/// Alerts started when the next alert arrives `gap_ms` after the last loud signal L of the first
/// event, and the room then stays quiet.
fn alerts_after_a_gap(gap_ms: u64) -> usize {
    let mut w = World::connected();
    let m = w.mark(PARENT);
    inject_noise_alert(&mut w);
    let l = w.now;
    quiet(&mut w, 10_000);
    assert_eq!(alerts_started(&w, m), 1, "the first event alerted");
    w.advance_by(l + gap_ms - w.now, 1);
    inject_noise_alert(&mut w);
    quiet(&mut w, 10_000);
    alerts_started(&w, m)
}

#[test]
fn the_noise_event_ends_exactly_after_two_quiet_minutes() {
    // spec: link-supervision/quiet-boundary
    assert_eq!(alerts_after_a_gap(119_999), 1, "same event: no new alert");
    assert_eq!(alerts_after_a_gap(120_000), 2, "a new event alerts again");
}

#[test]
fn short_knocks_never_reach_the_parent() {
    // spec: link-supervision/short-knocks-never-reach-the-parent
    let mut w = World::connected();
    let m = w.mark(PARENT);
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.2,
            hold_ms: 5_000,
            window_ms: None,
        },
    );
    loud(&mut w, 900);
    quiet(&mut w, 29_100);
    loud(&mut w, 900);
    quiet(&mut w, 60_000);
    assert_eq!(noise_alerts(&w), 0, "no noise alert");
    assert_eq!(alerts_started(&w, m), 0, "no noise event");
}

/// Loud baby heartbeats every 10 s (the gate stays loud) until the absolute time `t`.
fn loud_heartbeats_until(w: &mut World, t: u64, seq: &mut u64) {
    while w.now < t {
        *seq += 1;
        w.inject_data(
            PARENT,
            &json!({"type":"heartbeat","v":3,"t":1,"seq":*seq,"rms":0.5,"loud":true}).to_string(),
        );
        w.advance(10_000);
    }
}

#[test]
fn loud_heartbeats_keep_the_event_open() {
    // spec: link-supervision/loud-heartbeat-extends-the-event
    let mut w = World::connected();
    let m = w.mark(PARENT);
    inject_noise_alert(&mut w);
    let t = w.now;
    let mut seq = 1_000;
    loud_heartbeats_until(&mut w, t + 300_000, &mut seq);
    assert_eq!(events_ended(&w, m), 0, "the extended event is still open");
    // Control: the same alert without loud heartbeats ends the event.
    let mut c = World::connected();
    let mc = c.mark(PARENT);
    inject_noise_alert(&mut c);
    quiet(&mut c, 300_000);
    assert_eq!(events_ended(&c, mc), 1, "no heartbeat, the event ended");
}
