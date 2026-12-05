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

/// What the parent has seen after more loud noise: `escalations` since the mark, and `why`.
struct After<'a> {
    loud_ms: u64,
    escalations: usize,
    why: &'a str,
}

fn after(loud_ms: u64, escalations: usize, why: &str) -> After<'_> {
    After {
        loud_ms,
        escalations,
        why,
    }
}

/// After the step's loud noise, the expected escalations happened since mark `m`.
#[track_caller]
fn assert_escalations(w: &mut World, m: usize, step: After<'_>) {
    loud(w, step.loud_ms);
    assert_eq!(escalations(w, m), step.escalations, "{}", step.why);
}

#[test]
fn unacknowledged_noise_escalates_once_after_the_delay() {
    let mut w = escalating(Some(120_000));
    let m = w.mark(PARENT);
    assert_escalations(&mut w, m, after(110_000, 0, "not before the delay"));
    assert_escalations(&mut w, m, after(20_000, 1, "after the delay"));
    assert!(matches!(
        w.events_since(PARENT, m)
            .iter()
            .find(|e| matches!(e, LinkEvent::NoiseEscalated { .. })),
        Some(LinkEvent::NoiseEscalated { after_ms: 120_000 })
    ));
    assert_escalations(&mut w, m, after(120_000, 1, "once per event"));
}

#[test]
fn listen_stop_and_snooze_acknowledge_the_event() {
    // spec: link-supervision/parent-listens-in-time
    for ack in 0..3 {
        let mut w = escalating(Some(120_000));
        let m = w.mark(PARENT);
        loud(&mut w, 30_000);
        match ack {
            0 => w.input(PARENT, LinkInput::SetListen { enabled: true }),
            1 => w.input(PARENT, LinkInput::AcknowledgeNoise),
            _ => snooze_for(&mut w, 600_000),
        }
        // A snooze ends after 60 s of loud time (breakthrough), so its case stays under that.
        let loud_ms = if ack == 2 { 50_000 } else { 200_000 };
        assert_escalations(
            &mut w,
            m,
            after(loud_ms, 0, &format!("acknowledgment kind {ack}")),
        );
        quiet(&mut w, 200_000 - loud_ms);
        assert_eq!(
            escalations(&w, m),
            0,
            "acknowledgment kind {ack}, then quiet"
        );
    }
}

#[test]
fn an_event_that_starts_while_listening_is_acknowledged() {
    // spec: link-supervision/already-listening
    let mut w = escalating(Some(120_000));
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    let m = w.mark(PARENT);
    assert_escalations(
        &mut w,
        m,
        after(200_000, 0, "the parent was already listening"),
    );
}

#[test]
fn escalation_off_never_fires() {
    let mut w = escalating(None);
    let m = w.mark(PARENT);
    assert_escalations(&mut w, m, after(600_000, 0, "the escalation is off"));
}

#[test]
fn a_new_event_after_two_quiet_minutes_restarts_the_count() {
    // spec: link-supervision/new-event-after-quiet
    let mut w = escalating(Some(30_000));
    let m = w.mark(PARENT);
    assert_escalations(&mut w, m, after(40_000, 1, "the first event escalates"));
    quiet(&mut w, 130_000);
    let m2 = w.mark(PARENT);
    assert_escalations(&mut w, m2, after(20_000, 0, "fresh count"));
    assert_escalations(&mut w, m2, after(20_000, 1, "the new event escalates"));
}

#[test]
fn a_snooze_that_ends_in_noise_starts_the_count_over() {
    let mut w = escalating(Some(30_000));
    snooze_for(&mut w, 20_000);
    let m = w.mark(PARENT);
    let acknowledged = after(40_000, 0, "the snooze acknowledged it until it ended");
    assert_escalations(&mut w, m, acknowledged);
    assert_escalations(&mut w, m, after(40_000, 1, "the count started over"));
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

/// Loud noise (100 ms samples) up to the absolute time `t`, the last stretch in 1 ms steps.
fn loud_until(w: &mut World, t: u64) {
    let whole = (t - w.now) / 100 * 100;
    loud(w, whole);
    w.advance_by(t - w.now, 1);
}

/// Loud noise until the parent has seen the first noise alert; returns its arrival time T.
fn first_alert_time(w: &mut World) -> u64 {
    while noise_alerts(w) == 0 {
        loud(w, 100);
        assert!(w.now < 60_000, "no noise alert arrived");
    }
    w.now
}

/// Escalations of the parent since mark `m` at the absolute time `t`, noise staying loud.
fn escalations_at(w: &mut World, m: usize, t: u64) -> usize {
    loud_until(w, t);
    escalations(w, m)
}

#[test]
fn noise_nobody_reacts_to_escalates_exactly_at_the_delay() {
    // spec: link-supervision/noise-nobody-reacts-to
    let mut w = escalating(Some(120_000));
    let m = w.mark(PARENT);
    let t = first_alert_time(&mut w);
    assert_eq!(escalations_at(&mut w, m, t + 119_999), 0, "T + 119 999");
    assert_eq!(escalations_at(&mut w, m, t + 120_000), 1, "T + 120 000");
    assert_eq!(escalations_at(&mut w, m, t + 300_000), 1, "none after");
}

#[test]
fn timer_off_never_escalates_in_ten_minutes_of_noise() {
    // spec: link-supervision/timer-off-failure
    let mut w = escalating(None);
    let m = w.mark(PARENT);
    let t = first_alert_time(&mut w);
    assert_eq!(escalations_at(&mut w, m, t + 600_000), 0);
}

#[test]
fn a_delay_under_one_second_switches_the_timer_off() {
    // spec: link-supervision/minimum-delay-failure
    let mut off = escalating(Some(999));
    let m = off.mark(PARENT);
    let t = first_alert_time(&mut off);
    assert_eq!(escalations_at(&mut off, m, t + 10_000), 0, "999 ms is off");

    let mut on = escalating(Some(1_000));
    let m = on.mark(PARENT);
    let t = first_alert_time(&mut on);
    assert_eq!(escalations_at(&mut on, m, t + 999), 0, "T + 999");
    assert_eq!(escalations_at(&mut on, m, t + 1_000), 1, "1 000 ms is on");
}

#[test]
fn short_noise_then_quiet_ends_the_event_without_escalating() {
    // spec: link-supervision/short-noise-then-quiet
    let mut w = escalating(Some(120_000));
    let m = w.mark(PARENT);
    loud(&mut w, 1_500);
    assert_eq!(noise_alerts(&w), 1, "one alert");
    quiet(&mut w, 300_000);
    assert_eq!(
        escalations(&w, m),
        0,
        "the event ended after 2 quiet minutes"
    );
}

/// A noise alert as the baby's data channel delivers it, at the world's current time.
fn inject_noise_alert(w: &mut World) {
    let alert = json!({"type":"noise_alert","v":3,"rms":0.5,"t":1}).to_string();
    w.inject_data(PARENT, &alert);
}

/// Escalations seen when an escalated event's next alert arrives `gap_ms` after its last loud
/// signal L, and the room then stays quiet for the delay.
fn escalations_after_a_gap(gap_ms: u64) -> usize {
    let mut w = escalating(Some(5_000));
    let m = w.mark(PARENT);
    inject_noise_alert(&mut w);
    let l = w.now;
    quiet(&mut w, 10_000);
    assert_eq!(escalations(&w, m), 1, "the first event escalated");
    w.advance_by(l + gap_ms - w.now, 1);
    inject_noise_alert(&mut w);
    quiet(&mut w, 10_000);
    escalations(&w, m)
}

#[test]
fn the_noise_event_ends_exactly_after_two_quiet_minutes() {
    // spec: link-supervision/quiet-boundary
    assert_eq!(
        escalations_after_a_gap(119_999),
        1,
        "same event: no new count"
    );
    assert_eq!(
        escalations_after_a_gap(120_000),
        2,
        "a new event escalates again"
    );
}

#[test]
fn short_knocks_never_reach_the_parent() {
    // spec: link-supervision/short-knocks-never-reach-the-parent
    let mut w = escalating(Some(1_000));
    let m = w.mark(PARENT);
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.2,
            hold_ms: 5_000,
        },
    );
    loud(&mut w, 900);
    quiet(&mut w, 29_100);
    loud(&mut w, 900);
    quiet(&mut w, 60_000);
    assert_eq!(noise_alerts(&w), 0, "no noise alert");
    assert_eq!(escalations(&w, m), 0, "no noise event");
}

#[test]
fn a_delay_set_during_an_event_counts_from_then() {
    // spec: link-supervision/delay-set-during-an-event
    let mut w = World::connected();
    let m = w.mark(PARENT);
    let t = first_alert_time(&mut w);
    loud_until(&mut w, t + 60_000);
    escalation_delay(&mut w, Some(120_000));
    assert_eq!(escalations(&w, m), 0, "not at once");
    assert_eq!(escalations_at(&mut w, m, t + 179_999), 0, "T + 179 999");
    assert_eq!(escalations_at(&mut w, m, t + 180_000), 1, "T + 180 000");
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
fn loud_heartbeats_keep_the_event_open_until_it_escalates() {
    // spec: link-supervision/loud-heartbeat-extends-the-event
    let alert = json!({"type":"noise_alert","v":3,"rms":0.5,"t":1}).to_string();
    // A delay beyond the 2 quiet minutes: only an extended event can still escalate.
    let mut w = escalating(Some(150_000));
    let m = w.mark(PARENT);
    w.inject_data(PARENT, &alert);
    let t = w.now;
    let mut seq = 1_000;
    loud_heartbeats_until(&mut w, t + 140_000, &mut seq);
    assert_eq!(escalations(&w, m), 0, "before the delay");
    loud_heartbeats_until(&mut w, t + 170_000, &mut seq);
    assert_eq!(escalations(&w, m), 1, "the extended event escalated");
    // Control: the same alert without loud heartbeats ends the event and never escalates.
    let mut c = escalating(Some(150_000));
    let mc = c.mark(PARENT);
    c.inject_data(PARENT, &alert);
    quiet(&mut c, 300_000);
    assert_eq!(escalations(&c, mc), 0, "no heartbeat, the event ended");
}
