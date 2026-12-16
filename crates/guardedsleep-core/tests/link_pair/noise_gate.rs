//! The live noise gate and its threshold as the parent sees it.

use crate::common::*;
use guardedsleep_core::link::{AlertChannel, LinkEvent, LinkInput, LinkState};

fn peer_threshold(w: &World) -> Option<f64> {
    w.nodes[PARENT].events.iter().rev().find_map(|e| match e {
        LinkEvent::PeerStatus { status } => status.noise_threshold,
        _ => None,
    })
}

/// The levels of the noise alerts (no probes) the parent saw since `m`.
fn alerts_since(w: &World, m: usize) -> Vec<f64> {
    w.events_since(PARENT, m)
        .iter()
        .filter_map(|e| match e {
            LinkEvent::NoiseAlert {
                rms, probe: false, ..
            } => Some(*rms),
            _ => None,
        })
        .collect()
}

#[test]
fn noise_that_started_before_trust_is_announced_when_the_link_comes_up() {
    // spec: audio-monitoring/baby-still-crying-when-the-link-comes-up
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    // The gate turns loud while no parent is connected: the transition alert has nowhere to go.
    loud(&mut w, 3_000);
    assert_eq!(noise_alerts(&w), 0);
    w.start(PARENT, 2);
    let m = w.mark(PARENT);
    w.advance(5_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(
        alerts_since(&w, m),
        vec![0.5],
        "exactly one event, level 0.5, not a probe"
    );
}

#[test]
fn noise_that_stopped_before_the_link_comes_up_is_not_announced() {
    // spec: audio-monitoring/noise-stopped-before-the-link-comes-up
    let w = parent_joins_after_noise(5_000);
    assert_eq!(noise_alerts(&w), 0);
}

#[test]
fn a_loud_level_still_inside_the_hold_time_is_announced_once_when_the_gate_turns_loud() {
    // spec: audio-monitoring/hold-time-not-over-when-the-link-comes-up
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.2,
            hold_ms: 15_000,
            window_ms: None,
        },
    );
    w.start(PARENT, 2);
    // Loud from the start; the 15 s hold keeps the gate quiet while the link comes up.
    loud(&mut w, 5_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(
        noise_alerts(&w),
        0,
        "no event at trust while the gate is quiet"
    );
    loud(&mut w, 20_000);
    assert_eq!(
        noise_alerts(&w),
        1,
        "exactly one event when the gate turns loud"
    );
}

/// Feeds loud input in 100 ms steps until the parent hears the missed-events report or the
/// alert; both must arrive in that very step (events carry no timestamps, a step is the tick).
fn loud_until_reported(w: &mut World, m: usize) {
    for _ in 0..1_200 {
        loud(w, 100);
        let seen = w.events_since(PARENT, m);
        let missed = seen
            .iter()
            .any(|e| matches!(e, LinkEvent::MissedEvents { .. }));
        let alert = seen
            .iter()
            .any(|e| matches!(e, LinkEvent::NoiseAlert { .. }));
        if missed || alert {
            assert!(
                missed && alert,
                "the report and the alert arrive in the same step"
            );
            return;
        }
    }
    panic!("the link recovered and reported");
}

#[test]
fn noise_through_an_outage_follows_the_missed_events_report() {
    // spec: audio-monitoring/noise-through-an-outage
    let mut w = World::connected();
    w.set_net(BABY, false);
    w.advance(45_000);
    loud(&mut w, 3_000);
    let m = w.mark(PARENT);
    w.set_net(BABY, true);
    // The baby still hears the noise when the network returns: loud input in every step.
    loud_until_reported(&mut w, m);
    loud(&mut w, 2_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(alerts_since(&w, m), vec![0.5]);
    let order: Vec<&str> = w
        .events_since(PARENT, m)
        .iter()
        .filter_map(|e| match e {
            LinkEvent::MissedEvents { .. } => Some("missed"),
            LinkEvent::NoiseAlert { .. } => Some("alert"),
            _ => None,
        })
        .collect();
    assert_eq!(order, vec!["missed", "alert"], "the report comes first");
    let channels: Vec<AlertChannel> = w
        .events_since(PARENT, m)
        .iter()
        .filter_map(|e| match e {
            LinkEvent::AlertChannelDue { channel, .. } => Some(*channel),
            _ => None,
        })
        .collect();
    assert_eq!(
        channels,
        vec![AlertChannel::Vibration, AlertChannel::Sound],
        "each channel of the active setting starts once"
    );
    assert!(
        w.events_since(PARENT, m)
            .iter()
            .any(|e| matches!(e, LinkEvent::AlertToneDue { index: 0, .. })),
        "the warning tone starts"
    );
    let started = w
        .events_since(PARENT, m)
        .iter()
        .filter(|e| matches!(e, LinkEvent::NoiseAlertStarted { .. }))
        .count();
    assert_eq!(started, 1, "the parent alerts once");
}

/// The alert channels and warning tones the parent's core started since `m`.
fn alert_starts_since(w: &World, m: usize) -> (usize, usize) {
    let events = w.events_since(PARENT, m);
    let channels = events
        .iter()
        .filter(|e| matches!(e, LinkEvent::AlertChannelDue { .. }))
        .count();
    let tones = events
        .iter()
        .filter(|e| matches!(e, LinkEvent::AlertToneDue { .. }))
        .count();
    (channels, tones)
}

#[test]
fn a_paused_parent_gets_the_noise_and_starts_no_alert_channel() {
    // spec: audio-monitoring/paused-parent
    // A trusted link, not an outage: a pause ends when the connection is down (level 1), and the
    // baby buffers noise only while it is down, so the two never overlap ("Pause end time and
    // expiry"). The pause is 10 minutes; the noise comes less than 2 minutes after its last
    // loud report and stays below the breakthrough.
    let mut w = World::connected();
    pause_for(&mut w, 600_000);
    let m = w.mark(PARENT);
    loud(&mut w, 3_000);
    w.advance(5_000);
    assert_eq!(
        alerts_since(&w, m),
        vec![0.5],
        "the parent still gets the event"
    );
    assert!(
        !w.events_since(PARENT, m)
            .iter()
            .any(|e| matches!(e, LinkEvent::PauseEnded { .. })),
        "the pause is still active"
    );
    assert_eq!(
        alert_starts_since(&w, m),
        (0, 0),
        "no display alert, vibration or sound starts under the pause"
    );
}

#[test]
fn a_loud_room_on_a_trusted_link_gives_one_event() {
    // spec: audio-monitoring/loud-room-on-a-trusted-link
    let mut w = World::connected();
    let m = w.mark(PARENT);
    loud(&mut w, 60_000);
    assert_eq!(alerts_since(&w, m), vec![0.5]);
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
            window_ms: None,
        },
    );
    w.advance(1_000);
    assert_eq!(peer_threshold(&w), Some(0.4));
    assert!(w.nodes[BABY].events.iter().any(|e| matches!(
        e,
        LinkEvent::NoiseGateChanged { threshold, hold_ms: 2_000, .. } if *threshold == 0.4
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
        w.input(
            BABY,
            LinkInput::SetNoiseGate {
                threshold,
                hold_ms,
                window_ms: None,
            },
        );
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
            window_ms: None,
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
            window_ms: None,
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
            window_ms: None,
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
