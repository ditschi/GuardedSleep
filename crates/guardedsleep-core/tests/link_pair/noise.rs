//! Snooze, probe, quiet request and microphone silence.

use crate::common::*;
use guardedsleep_core::link::{LinkAction, LinkEvent, LinkInput};
use guardedsleep_core::protocol::{DeviceStatus, Ringer};
use serde_json::json;

/// The alerts since mark `m`; `probe` restricts them to probe or level alerts, `None` counts
/// both.
fn alerts_since(w: &World, m: usize, probe: Option<bool>) -> usize {
    w.count_events(PARENT, m, |e| {
        matches!(e, LinkEvent::NoiseAlert { probe: p, .. } if probe.is_none_or(|want| *p == want))
    })
}

/// The alerts the parent raised since mark `m`.
fn started_since(w: &World, m: usize) -> usize {
    w.count_events(PARENT, m, |e| {
        matches!(e, LinkEvent::NoiseAlertStarted { .. })
    })
}

#[test]
fn a_pause_suppresses_noise_alerts_only() {
    let mut w = World::connected();
    snooze_for(&mut w, 20_000);
    let m = w.mark(PARENT);
    loud(&mut w, 1_000);
    assert!(alerts_since(&w, m, None) >= 1, "the report still arrives");
    assert_eq!(started_since(&w, m), 0, "but raises no alert");
    // Probe alerts are user-initiated and never snoozed.
    quiet(&mut w, 1_000);
    let m = w.mark(PARENT);
    w.input(PARENT, LinkInput::RequestProbe);
    assert_eq!(alerts_since(&w, m, Some(true)), 1);
    // Link escalation ignores snooze completely.
    w.set_net(BABY, false);
    w.advance(70_000);
    assert!(w.status(PARENT).level >= 2);
    assert!(w.count_events(PARENT, 0, is_link_lost) >= 1);
    // After the snooze ends, alerts are normal again.
    w.set_net(BABY, true);
    w.advance(30_000);
    quiet(&mut w, 1_000);
    let m = w.mark(PARENT);
    loud(&mut w, 1_000);
    assert!(alerts_since(&w, m, None) >= 1);
}

#[test]
fn probe_makes_the_baby_send_a_probe_alert_and_play_nothing() {
    let mut w = World::connected();
    let m = w.mark(PARENT);
    w.input(PARENT, LinkInput::RequestProbe);
    assert!(w.nodes[BABY].mic_calls.is_empty());
    assert_eq!(
        w.count_events(PARENT, m, |e| matches!(
            e,
            LinkEvent::NoiseAlert { probe: true, .. }
        )),
        1
    );
    assert_eq!(
        w.count_events(PARENT, m, |e| matches!(
            e,
            LinkEvent::NoiseAlertStarted { test: true, .. }
        )),
        1
    );
}

#[test]
fn probe_before_verification_does_nothing() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(PARENT, 2);
    w.input(PARENT, LinkInput::RequestProbe);
    w.input(PARENT, LinkInput::RequestQuiet);
    assert_eq!(w.nodes[BABY].apply_quiet_calls, 0);
}

#[test]
fn quiet_request_needs_a_verified_attempt_and_is_rate_limited() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(PARENT, 2);
    w.input(PARENT, LinkInput::RequestQuiet);
    w.start(BABY, 1);
    w.advance(5_000);
    assert_eq!(
        w.nodes[BABY].apply_quiet_calls, 0,
        "request before verification is not queued"
    );
    w.input(PARENT, LinkInput::RequestQuiet);
    assert_eq!(w.nodes[BABY].apply_quiet_calls, 1);
    w.advance(5_000);
    w.input(PARENT, LinkInput::RequestQuiet);
    assert_eq!(
        w.nodes[BABY].apply_quiet_calls, 1,
        "second request inside 10 s is dropped"
    );
    w.advance(6_000);
    w.input(PARENT, LinkInput::RequestQuiet);
    assert_eq!(w.nodes[BABY].apply_quiet_calls, 2);

    // The platform answers; the parent sees the new state.
    let m = w.mark(PARENT);
    w.input(
        BABY,
        LinkInput::QuietApplied {
            state: DeviceStatus {
                quiet_active: Some(true),
                ringer: Some(Ringer::Silent),
                ..Default::default()
            },
        },
    );
    assert!(w.events_since(PARENT, m).iter().any(|e| matches!(
        e,
        LinkEvent::PeerStatus { status } if status.quiet_active == Some(true)
    )));
}

#[test]
fn baby_never_applies_quiet_when_the_request_arrives_unverified() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    w.advance(500);
    let acts = w.nodes[BABY].link.handle(
        w.now,
        LinkInput::AttemptDataMessage {
            attempt: 1,
            text: json!({"type":"quiet_request","v":3}).to_string(),
        },
    );
    assert!(!acts.iter().any(|a| matches!(a, LinkAction::ApplyQuiet)));
}

#[test]
fn mic_silence_for_30_seconds_is_reported_and_clears_on_signal() {
    let mut w = World::connected();
    let silent = |w: &World| {
        w.nodes[PARENT]
            .events
            .iter()
            .rev()
            .find_map(|e| match e {
                LinkEvent::PeerStatus { status } => Some(status.mic_silent),
                _ => None,
            })
            .flatten()
    };
    for _ in 0..290 {
        w.advance_by(100, 100);
        w.input(BABY, LinkInput::AudioLevel { rms: 0.0 });
    }
    assert_ne!(silent(&w), Some(true), "not yet after 29 s");
    for _ in 0..20 {
        w.advance_by(100, 100);
        w.input(BABY, LinkInput::AudioLevel { rms: 0.0 });
    }
    assert_eq!(silent(&w), Some(true));
    w.advance_by(100, 100);
    w.input(BABY, LinkInput::AudioLevel { rms: 0.0001 });
    assert_eq!(silent(&w), Some(false));
}

#[test]
fn near_zero_but_nonzero_audio_is_not_silent() {
    let mut w = World::connected();
    for _ in 0..400 {
        w.advance_by(100, 100);
        w.input(BABY, LinkInput::AudioLevel { rms: 0.000_001 });
    }
    assert!(!w.nodes[PARENT].events.iter().any(|e| matches!(
        e,
        LinkEvent::PeerStatus { status } if status.mic_silent == Some(true)
    )));
}
