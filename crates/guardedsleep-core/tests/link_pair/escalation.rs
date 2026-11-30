//! Noise escalation (the discreet alert style).

use crate::common::*;
use guardedsleep_core::link::{LinkEvent, LinkInput};
use serde_json::json;

fn escalations(w: &World, m: usize) -> usize {
    w.count_events(PARENT, m, |e| matches!(e, LinkEvent::NoiseEscalated { .. }))
}

fn escalation_delay(w: &mut World, after_ms: Option<u64>) {
    w.input(PARENT, LinkInput::SetNoiseEscalation { after_ms });
}

/// A connected pair whose parent escalates unacknowledged noise after `after_ms`.
fn escalating(after_ms: Option<u64>) -> World {
    let mut w = World::connected();
    escalation_delay(&mut w, after_ms);
    w
}

/// After `ms` more of loud noise, `expected` escalations happened since mark `m`.
fn assert_escalations(w: &mut World, m: usize, ms: u64, expected: usize) {
    loud(w, ms);
    assert_eq!(escalations(w, m), expected);
}

#[test]
fn unacknowledged_noise_escalates_once_after_the_delay() {
    let mut w = escalating(Some(60_000));
    let m = w.mark(PARENT);
    assert_escalations(&mut w, m, 50_000, 0); // not before the delay
    assert_escalations(&mut w, m, 20_000, 1); // after the delay
    assert!(matches!(
        w.events_since(PARENT, m)
            .iter()
            .find(|e| matches!(e, LinkEvent::NoiseEscalated { .. })),
        Some(LinkEvent::NoiseEscalated { after_ms: 60_000 })
    ));
    assert_escalations(&mut w, m, 60_000, 1); // once per event
}

#[test]
fn listen_stop_and_snooze_acknowledge_the_event() {
    for ack in 0..3 {
        let mut w = escalating(Some(60_000));
        let m = w.mark(PARENT);
        loud(&mut w, 20_000);
        match ack {
            0 => w.input(PARENT, LinkInput::SetListen { enabled: true }),
            1 => w.input(PARENT, LinkInput::AcknowledgeNoise),
            _ => snooze_for(&mut w, 600_000),
        }
        assert_escalations(&mut w, m, 90_000, 0); // acknowledgment kind {ack}
    }
}

#[test]
fn an_event_that_starts_while_listening_is_acknowledged() {
    let mut w = escalating(Some(30_000));
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    let m = w.mark(PARENT);
    assert_escalations(&mut w, m, 90_000, 0); // the parent was already listening
}

#[test]
fn escalation_off_never_fires() {
    let mut w = escalating(None);
    let m = w.mark(PARENT);
    assert_escalations(&mut w, m, 150_000, 0); // the escalation is off
}

#[test]
fn a_delay_set_during_an_event_counts_from_then() {
    let mut w = World::connected();
    let m = w.mark(PARENT);
    loud(&mut w, 90_000);
    escalation_delay(&mut w, Some(60_000));
    assert_escalations(&mut w, m, 30_000, 0); // armed late: no immediate switch
    assert_escalations(&mut w, m, 40_000, 1); // the delay counted from the setting
}

#[test]
fn a_new_event_after_two_quiet_minutes_restarts_the_count() {
    let mut w = escalating(Some(30_000));
    let m = w.mark(PARENT);
    assert_escalations(&mut w, m, 40_000, 1); // the first event escalates
    quiet(&mut w, 130_000);
    let m2 = w.mark(PARENT);
    assert_escalations(&mut w, m2, 20_000, 0); // fresh count
    assert_escalations(&mut w, m2, 20_000, 1); // the new event escalates
}

#[test]
fn a_snooze_that_ends_in_noise_starts_the_count_over() {
    let mut w = escalating(Some(30_000));
    snooze_for(&mut w, 20_000);
    let m = w.mark(PARENT);
    assert_escalations(&mut w, m, 40_000, 0); // the snooze acknowledged it until it ended
    assert_escalations(&mut w, m, 40_000, 1); // the count started over
}

/// A snoozed noise event, the baby's gate loud through the bursts of crying, the snooze ends while
/// a heartbeat falls into a breath between bursts (low level). Returns the escalations.
fn escalations_when_the_snooze_ends_in_a_breath(gate_loud: bool) -> usize {
    let mut w = escalating(Some(5_000));
    snooze_for(&mut w, 60_000);
    loud(&mut w, 1_000);
    assert_eq!(noise_alerts(&w), 1, "the snoozed alert reached the parent");
    quiet(&mut w, 54_000);
    w.inject_data(
        PARENT,
        &json!({"type":"heartbeat","v":3,"t":1,"seq":99,"rms":0.01,"loud":gate_loud}).to_string(),
    );
    let m = w.mark(PARENT);
    quiet(&mut w, 15_000);
    escalations(&w, m)
}

#[test]
fn a_snooze_that_ends_in_a_breath_of_loud_crying_still_alerts() {
    // The gate is loud in the heartbeat although its level fell below the threshold.
    assert_eq!(escalations_when_the_snooze_ends_in_a_breath(true), 1);
    // Control: the same heartbeat without a loud gate does not keep the event alive.
    assert_eq!(escalations_when_the_snooze_ends_in_a_breath(false), 0);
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

#[test]
fn a_test_alert_never_escalates() {
    let mut w = escalating(Some(5_000));
    let m = w.mark(PARENT);
    w.input(PARENT, LinkInput::RequestProbe);
    w.advance(60_000);
    assert_eq!(escalations(&w, m), 0);
}
