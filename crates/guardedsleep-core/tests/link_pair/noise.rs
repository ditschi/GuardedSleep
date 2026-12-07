//! Pause, probe, quiet request and microphone silence.

use crate::common::*;
use guardedsleep_core::link::{
    LinkAction, LinkEvent, LinkInput, PROBE_TONE_HZ, PROBE_TONE_MS, PROBE_TONE_RMS,
    SILENCE_REQUEST_WINDOW_MS,
};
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

// spec: parent-alerts/test-before-going-to-bed
#[test]
fn the_asking_links_audio_opens_for_the_probe_tone_only_and_the_baby_plays_nothing() {
    let mut w = World::connected();
    quiet(&mut w, 1_000);
    assert!(
        w.nodes[BABY].mic_calls.is_empty(),
        "a quiet room opens nothing"
    );
    w.input(PARENT, LinkInput::RequestProbe);
    assert_eq!(
        w.nodes[BABY].probe_tones,
        vec![(PROBE_TONE_HZ, PROBE_TONE_MS, PROBE_TONE_RMS)],
        "one tone, with the core's values"
    );
    assert_eq!(
        w.nodes[BABY].mic_calls,
        vec![true],
        "audio opens for the tone"
    );
    w.advance(PROBE_TONE_MS - 500);
    assert_eq!(
        w.nodes[BABY].mic_calls,
        vec![true],
        "still open inside the window"
    );
    w.advance(1_500);
    assert_eq!(
        w.nodes[BABY].mic_calls,
        vec![true, false],
        "closed again once the tone is over"
    );
    // A second test while no tone runs gives a second tone.
    w.input(PARENT, LinkInput::RequestProbe);
    assert_eq!(w.nodes[BABY].probe_tones.len(), 2);
}

#[test]
fn a_pause_suppresses_noise_alerts_only() {
    let mut w = World::connected();
    pause_for(&mut w, 20_000);
    let m = w.mark(PARENT);
    loud(&mut w, 1_000);
    assert!(alerts_since(&w, m, None) >= 1, "the report still arrives");
    assert_eq!(started_since(&w, m), 0, "but raises no alert");
    // Probe alerts are user-initiated and never paused.
    quiet(&mut w, 1_000);
    let m = w.mark(PARENT);
    w.input(PARENT, LinkInput::RequestProbe);
    assert_eq!(alerts_since(&w, m, Some(true)), 1);
    // Link escalation ignores the pause completely.
    w.set_net(BABY, false);
    w.advance(70_000);
    assert!(w.status(PARENT).level >= 2);
    assert!(w.count_events(PARENT, 0, is_link_lost) >= 1);
    // After the pause ends, alerts are normal again.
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
    // Audio opens for the tone window only (the test below); nothing plays on the baby phone.
    assert_eq!(w.nodes[BABY].mic_calls, vec![true]);
    assert_eq!(w.nodes[BABY].apply_quiet_calls, 0);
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
    // spec: audio-monitoring/requests-exactly-10-s-apart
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
    w.advance(9_999);
    w.input(PARENT, LinkInput::RequestQuiet);
    assert_eq!(
        w.nodes[BABY].apply_quiet_calls, 1,
        "a request 9 999 ms after the last is dropped"
    );
    w.advance(1);
    w.input(PARENT, LinkInput::RequestQuiet);
    assert_eq!(
        w.nodes[BABY].apply_quiet_calls, 2,
        "the dropped request did not move the timer"
    );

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

fn quiet_on() -> DeviceStatus {
    DeviceStatus {
        quiet_active: Some(true),
        ringer: Some(Ringer::Silent),
        ..Default::default()
    }
}

/// The `PeerStatus` events the parent got since `m`, as `quiet_active` values.
fn parent_quiet_answers(w: &World, m: usize) -> Vec<Option<bool>> {
    w.events_since(PARENT, m)
        .iter()
        .filter_map(|e| match e {
            LinkEvent::PeerStatus { status } => Some(status.quiet_active),
            _ => None,
        })
        .collect()
}

fn device_statuses_sent(w: &World, n: usize) -> usize {
    w.nodes[n]
        .data_sent
        .iter()
        .filter(|(_, m)| m["type"] == "device_status")
        .count()
}

/// A connected pair whose baby platform has reported a first status.
fn connected_with_status() -> World {
    let mut w = World::connected();
    w.status_input(BABY, DeviceStatus::default());
    w
}

#[test]
fn silence_request_window_is_the_rate_limit_plus_one_second() {
    // spec: audio-monitoring/no-do-not-disturb-access-on-the-baby
    assert_eq!(SILENCE_REQUEST_WINDOW_MS, 11_000);
}

#[test]
fn request_that_is_not_accepted_still_gets_an_answer() {
    // spec: audio-monitoring/request-that-is-not-accepted-still-gets-an-answer
    let mut w = connected_with_status();
    w.input(PARENT, LinkInput::RequestQuiet);
    w.input(BABY, LinkInput::QuietApplied { state: quiet_on() });
    w.advance(5_000);
    let m = w.mark(PARENT);
    w.input(PARENT, LinkInput::RequestQuiet);
    assert_eq!(w.nodes[BABY].apply_quiet_calls, 1, "not applied twice");
    assert_eq!(parent_quiet_answers(&w, m), vec![Some(true)]);
}

#[test]
fn accepted_request_with_unchanged_state_still_answers() {
    // spec: audio-monitoring/request-while-quiet-mode-is-already-on
    let mut w = connected_with_status();
    w.status_input(BABY, quiet_on());
    w.advance(11_000);
    w.input(PARENT, LinkInput::RequestQuiet);
    assert_eq!(w.nodes[BABY].apply_quiet_calls, 1);
    let m = w.mark(PARENT);
    w.input(BABY, LinkInput::QuietApplied { state: quiet_on() });
    assert_eq!(
        parent_quiet_answers(&w, m),
        vec![Some(true)],
        "an unchanged state is still reported after a request"
    );
}

#[test]
fn rate_limit_belongs_to_the_link_not_the_attempt() {
    // spec: audio-monitoring/rate-limit-across-a-recovery
    let mut w = connected_with_status();
    w.input(PARENT, LinkInput::RequestQuiet);
    w.input(BABY, LinkInput::QuietApplied { state: quiet_on() });
    let before = w.nodes[PARENT].link.live_attempt();
    assert!(before.is_some(), "a live attempt before the outage");
    // The peer connection fails: the core drops the attempt and recovers on a new one.
    w.input(
        PARENT,
        LinkInput::AttemptPcState {
            attempt: before.expect("live attempt"),
            state: "failed".into(),
        },
    );
    w.advance(5_000);
    assert_eq!(
        w.state(PARENT),
        guardedsleep_core::link::LinkState::Connected
    );
    let after = w.nodes[PARENT].link.live_attempt();
    assert!(after.is_some(), "a live attempt after the recovery");
    assert_ne!(after, before, "the recovery made a new attempt");
    let m = w.mark(PARENT);
    w.input(PARENT, LinkInput::RequestQuiet);
    assert_eq!(
        w.nodes[BABY].apply_quiet_calls, 1,
        "not applied on the new attempt"
    );
    assert!(parent_quiet_answers(&w, m).contains(&Some(true)));
}

#[test]
fn request_while_the_link_is_down_sends_nothing() {
    // spec: audio-monitoring/request-while-the-link-is-down
    let mut w = connected_with_status();
    w.set_net(PARENT, false);
    w.advance(30_000);
    let count = |w: &World| {
        w.nodes[PARENT]
            .data_sent
            .iter()
            .filter(|(_, m)| m["type"] == "quiet_request")
            .count()
    };
    let before = count(&w);
    w.input(PARENT, LinkInput::RequestQuiet);
    assert_eq!(count(&w), before);
}

#[test]
fn request_before_the_first_platform_status_gets_no_answer() {
    // spec: audio-monitoring/request-before-the-first-platform-status
    let mut w = World::connected();
    let m = w.mark(PARENT);
    let before = device_statuses_sent(&w, BABY);
    w.input(PARENT, LinkInput::RequestQuiet);
    // Unanswered up to 10 999 ms: the parent's window (11 000 ms) is what ends the request.
    w.advance(10_999);
    assert_eq!(
        device_statuses_sent(&w, BABY),
        before,
        "no status answer is sent from an empty platform status"
    );
    assert!(
        parent_quiet_answers(&w, m).is_empty(),
        "the parent received no answer"
    );
    assert_eq!(
        w.nodes[BABY].apply_quiet_calls, 1,
        "the baby still applies the request, it just has no status to answer with"
    );
}

#[test]
fn two_requests_in_one_tick_give_one_answer() {
    // spec: audio-monitoring/two-requests-in-one-tick
    let mut w = connected_with_status();
    w.input(PARENT, LinkInput::RequestQuiet);
    w.status_input(BABY, quiet_on());
    w.advance(1_000);
    let before = device_statuses_sent(&w, BABY);
    let text = json!({"type":"quiet_request","v":3}).to_string();
    w.inject_data(BABY, &text);
    w.inject_data(BABY, &text);
    assert_eq!(
        device_statuses_sent(&w, BABY),
        before + 1,
        "two not-due requests at one clock value, one answer"
    );
}

#[test]
fn a_repeated_identical_status_reaches_the_parent_as_an_event() {
    // spec: audio-monitoring/request-while-quiet-mode-is-already-on
    let mut w = connected_with_status();
    w.status_input(BABY, quiet_on());
    let m = w.mark(PARENT);
    w.advance(11_000);
    w.input(PARENT, LinkInput::RequestQuiet);
    w.input(BABY, LinkInput::QuietApplied { state: quiet_on() });
    assert_eq!(parent_quiet_answers(&w, m), vec![Some(true)]);
}

#[test]
fn the_parent_only_ever_sends_the_request_to_silence() {
    // spec: audio-monitoring/parent-cannot-turn-quiet-mode-off
    let mut w = connected_with_status();
    w.status_input(BABY, quiet_on());
    for _ in 0..4 {
        w.advance(11_000);
        w.input(PARENT, LinkInput::RequestQuiet);
        w.input(BABY, LinkInput::QuietApplied { state: quiet_on() });
    }
    let quiet_types: Vec<String> = w.nodes[PARENT]
        .data_sent
        .iter()
        .filter_map(|(_, m)| m["type"].as_str())
        .filter(|t| t.contains("quiet"))
        .map(str::to_owned)
        .collect();
    assert_eq!(
        quiet_types,
        vec!["quiet_request"; 4],
        "no message that ends quiet mode"
    );
    assert_eq!(
        w.nodes[BABY].apply_quiet_calls, 4,
        "each request only asks to apply"
    );
    let m = w.mark(PARENT);
    w.advance(15_000);
    assert!(
        parent_quiet_answers(&w, m)
            .iter()
            .all(|q| *q != Some(false)),
        "the baby's quiet mode is never reported off because of the parent"
    );
}
