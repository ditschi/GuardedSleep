//! The live noise gate and its threshold as the parent sees it.

use crate::common::*;
use guardedsleep_core::link::{LinkEvent, LinkInput, LinkState};

fn peer_threshold(w: &World) -> Option<f64> {
    w.nodes[PARENT].events.iter().rev().find_map(|e| match e {
        LinkEvent::PeerStatus { status } => status.noise_threshold,
        _ => None,
    })
}

#[test]
fn noise_that_started_before_trust_is_announced_when_the_link_comes_up() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    // The gate turns loud while no parent is connected: the transition alert has nowhere to go.
    loud(&mut w, 3_000);
    assert_eq!(noise_alerts(&w), 0);
    w.start(PARENT, 2);
    w.advance(5_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(
        noise_alerts(&w),
        1,
        "the parent must hear about noise that is still going on"
    );
}

#[test]
fn noise_during_an_outage_is_announced_when_the_link_recovers() {
    let mut w = World::connected();
    w.set_net(BABY, false);
    w.advance(45_000);
    loud(&mut w, 3_000);
    let before = noise_alerts(&w);
    w.set_net(BABY, true);
    w.advance(60_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert!(
        noise_alerts(&w) > before,
        "noise that went on through the outage must be announced on recovery"
    );
}

#[test]
fn baby_status_carries_the_live_noise_threshold_to_the_parent() {
    let mut w = World::connected();
    assert_eq!(peer_threshold(&w), Some(0.2));
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.4,
            hold_ms: 2_000,
        },
    );
    w.advance(1_000);
    assert_eq!(peer_threshold(&w), Some(0.4));
    assert!(w.nodes[BABY].events.iter().any(|e| matches!(
        e,
        LinkEvent::NoiseGateChanged { threshold, hold_ms: 2_000 } if *threshold == 0.4
    )));
}

#[test]
fn invalid_noise_gate_settings_are_ignored() {
    let mut w = World::connected();
    for (threshold, hold_ms) in [
        (0.0, 2_000),
        (0.001, 2_000),
        (1.01, 2_000),
        (f64::NAN, 2_000),
        (f64::INFINITY, 2_000),
        (0.3, 999),
        (0.3, 15_001),
    ] {
        w.input(BABY, LinkInput::SetNoiseGate { threshold, hold_ms });
    }
    w.advance(1_000);
    assert_eq!(peer_threshold(&w), Some(0.2));
    assert!(
        !w.nodes[BABY]
            .events
            .iter()
            .any(|e| matches!(e, LinkEvent::NoiseGateChanged { .. }))
    );
}

#[test]
fn raising_the_threshold_live_stops_alerts_for_the_same_sound() {
    let mut w = World::connected();
    quiet(&mut w, 1_000);
    loud(&mut w, 1_500);
    assert_eq!(noise_alerts(&w), 1);
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.9,
            hold_ms: 1_000,
        },
    );
    quiet(&mut w, 500);
    loud(&mut w, 3_000);
    assert_eq!(noise_alerts(&w), 1, "0.5 is below the new threshold");
}

#[test]
fn a_gate_change_during_a_loud_state_does_not_alert_twice() {
    let mut w = World::connected();
    loud(&mut w, 1_500);
    assert_eq!(noise_alerts(&w), 1);
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.2,
            hold_ms: 1_000,
        },
    );
    loud(&mut w, 3_000);
    assert_eq!(noise_alerts(&w), 1);
}

#[test]
fn a_child_walking_around_makes_the_room_active_without_a_noise_alert() {
    // spec: audio-monitoring/child-walks-around
    // spec: audio-monitoring/activity-reaches-the-parent
    let mut w = World::connected();
    // The default hold time (the test world shortens it to 300 ms).
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.2,
            hold_ms: 5_000,
        },
    );
    // Four 1 500 ms bursts (6 000 ms loud) in 40 s, each far below the gate's hold time.
    for _ in 0..4 {
        loud(&mut w, 1_500);
        quiet(&mut w, 8_500);
    }
    // One more heartbeat interval so the baby states the flag while the window still holds it.
    quiet(&mut w, 12_000);
    assert_eq!(
        noise_alerts(&w),
        0,
        "bursts below the hold time are no noise alert"
    );
    assert!(
        w.nodes[PARENT]
            .events
            .iter()
            .any(|e| matches!(e, LinkEvent::PeerHeartbeat { active: true, .. })),
        "the parent must be told that the room is active"
    );
}
