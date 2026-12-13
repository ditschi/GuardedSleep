//! The audio tail: the microphone path stays open after the last loud sample of a noise event
//! that passed the hold (`noise-hold-and-audio-tail`).

use crate::common::*;
use guardedsleep_core::link::{LinkEvent, LinkInput};
use proptest::prelude::*;

fn connected() -> World {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    w.start(PARENT, 2);
    w.advance(5_000);
    w
}

fn mic_open(w: &World) -> bool {
    w.nodes[BABY].mic_calls.last() == Some(&true)
}

fn set_tail(w: &mut World, tail_ms: u64) {
    w.input(BABY, LinkInput::SetAudioTail { tail_ms });
}

/// Quiet levels in 100 ms steps until the path closes; `Some(now)` of the first closed step, or
/// `None` when `max_ms` pass first.
fn quiet_until_closed(w: &mut World, max_ms: u64) -> Option<u64> {
    for _ in 0..(max_ms / 100) {
        quiet(w, 100);
        if !mic_open(w) {
            return Some(w.now);
        }
    }
    None
}

/// A cry of `cry_ms`; the time of its last loud sample.
fn cry(w: &mut World, cry_ms: u64) -> u64 {
    loud(w, cry_ms);
    w.now
}

#[test]
fn the_path_closes_at_the_last_loud_sample_plus_the_tail() {
    // spec: audio-monitoring/audio-continues-after-the-last-loud-sample
    let mut w = connected();
    set_tail(&mut w, 8_000);
    let last_loud = cry(&mut w, 2_000);
    assert!(mic_open(&w));
    assert_eq!(quiet_until_closed(&mut w, 20_000), Some(last_loud + 8_000));
}

#[test]
fn a_whimper_inside_the_tail_restarts_it_without_a_new_event() {
    // spec: audio-monitoring/a-sound-inside-the-tail-restarts-it
    let mut w = connected();
    set_tail(&mut w, 8_000);
    cry(&mut w, 2_000);
    quiet(&mut w, 5_000);
    assert!(mic_open(&w), "the gate is quiet, the tail runs");
    let alerts = noise_alerts(&w);
    // Shorter than the 300 ms hold time of this setup: the gate stays quiet.
    let last_loud = cry(&mut w, 200);
    assert_eq!(quiet_until_closed(&mut w, 20_000), Some(last_loud + 8_000));
    assert_eq!(noise_alerts(&w), alerts);
}

#[test]
fn a_whimper_after_the_tail_opens_nothing() {
    // spec: audio-monitoring/cap-on-the-tail
    let mut w = connected();
    set_tail(&mut w, 2_000);
    cry(&mut w, 2_000);
    assert!(quiet_until_closed(&mut w, 10_000).is_some());
    let calls = w.nodes[BABY].mic_calls.len();
    loud(&mut w, 200);
    quiet(&mut w, 1_000);
    assert_eq!(w.nodes[BABY].mic_calls.len(), calls);
}

#[test]
fn a_long_cry_streams_the_whole_time() {
    // spec: audio-monitoring/a-long-cry-is-not-cut-by-the-cap
    let mut w = connected();
    for _ in 0..30 {
        loud(&mut w, 10_000);
        assert!(mic_open(&w));
    }
}

#[test]
fn listening_goes_on_past_the_tail() {
    // spec: audio-monitoring/listening-goes-on-past-the-tail-failure-guard
    let mut w = connected();
    set_tail(&mut w, 2_000);
    cry(&mut w, 2_000);
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    quiet(&mut w, 30_000);
    assert!(mic_open(&w));
}

#[test]
fn changing_the_tail_while_quiet_opens_nothing() {
    // spec: audio-monitoring/changing-the-tail-while-quiet-failure-guard
    let mut w = connected();
    set_tail(&mut w, 2_000);
    cry(&mut w, 2_000);
    assert!(quiet_until_closed(&mut w, 10_000).is_some());
    let calls = w.nodes[BABY].mic_calls.len();
    let alerts = noise_alerts(&w);
    set_tail(&mut w, 60_000);
    quiet(&mut w, 2_000);
    assert_eq!(w.nodes[BABY].mic_calls.len(), calls);
    assert_eq!(noise_alerts(&w), alerts);
}

#[test]
fn a_tail_of_5_seconds_closes_5_seconds_after_the_last_loud_sample() {
    // spec: audio-monitoring/tail-of-5-seconds
    let mut w = connected();
    set_tail(&mut w, 5_000);
    let last_loud = cry(&mut w, 2_000);
    assert_eq!(quiet_until_closed(&mut w, 20_000), Some(last_loud + 5_000));
}

#[test]
fn a_new_sound_inside_the_tail_that_lasts_the_hold_time_is_a_new_event() {
    // spec: audio-monitoring/a-sound-inside-the-tail-lasts-the-hold-time
    let mut w = connected();
    set_tail(&mut w, 8_000);
    cry(&mut w, 2_000);
    quiet(&mut w, 5_000);
    let alerts = noise_alerts(&w);
    // Longer than the 300 ms hold time of this setup: the gate turns loud again.
    let last_loud = cry(&mut w, 1_000);
    assert_eq!(noise_alerts(&w), alerts + 1);
    assert_eq!(quiet_until_closed(&mut w, 20_000), Some(last_loud + 8_000));
}

#[test]
fn paused_alerts_do_not_stop_the_tail() {
    // spec: audio-monitoring/paused-alerts-do-not-stop-the-tail
    let mut w = connected();
    set_tail(&mut w, 8_000);
    pause_for(&mut w, 600_000);
    let last_loud = cry(&mut w, 2_000);
    assert!(mic_open(&w));
    assert_eq!(quiet_until_closed(&mut w, 20_000), Some(last_loud + 8_000));
}

#[test]
fn the_shortest_tail_closes_with_the_gate_release() {
    // spec: audio-monitoring/minimum-tail-is-today-s-behaviour
    let mut w = connected();
    set_tail(&mut w, 2_000);
    let last_loud = cry(&mut w, 2_000);
    assert_eq!(quiet_until_closed(&mut w, 10_000), Some(last_loud + 2_000));
}

#[test]
fn a_shorter_tail_set_mid_tail_closes_the_path_at_once_but_not_before_the_release() {
    // spec: audio-monitoring/shorter-tail-applies-at-once
    let mut w = connected();
    set_tail(&mut w, 30_000);
    let last_loud = cry(&mut w, 2_000);
    quiet(&mut w, 10_000);
    assert!(mic_open(&w));
    set_tail(&mut w, 5_000);
    assert!(!mic_open(&w), "the new end lies in the past");
    // A shorter tail whose end is still ahead only moves the end.
    let mut w = connected();
    set_tail(&mut w, 30_000);
    let last_loud_2 = cry(&mut w, 2_000);
    quiet(&mut w, 1_000);
    set_tail(&mut w, 2_000);
    assert!(mic_open(&w), "the gate has not released yet");
    assert_eq!(
        quiet_until_closed(&mut w, 10_000),
        Some(last_loud_2 + 2_000)
    );
    assert!(last_loud > 0);
}

#[test]
fn an_out_of_range_tail_is_ignored() {
    // spec: audio-monitoring/audio-tail-below-the-minimum-is-raised
    let mut w = connected();
    set_tail(&mut w, 1_999);
    set_tail(&mut w, 60_001);
    let last_loud = cry(&mut w, 2_000);
    assert_eq!(quiet_until_closed(&mut w, 30_000), Some(last_loud + 15_000));
}

#[test]
fn a_sound_that_never_passed_the_hold_has_no_tail() {
    // spec: audio-monitoring/sound-that-never-passed-the-hold-time-leaves-no-tail
    let mut w = connected();
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.2,
            hold_ms: 5_000,
        },
    );
    loud(&mut w, 3_000);
    quiet(&mut w, 20_000);
    assert!(!w.nodes[BABY].mic_calls.contains(&true));
    assert_eq!(noise_alerts(&w), 0);
}

/// The gate-driven part of what the parent saw: alerts and event ends, in order.
fn alert_log(w: &World) -> Vec<String> {
    w.nodes[PARENT]
        .events
        .iter()
        .filter(|e| {
            matches!(
                e,
                LinkEvent::NoiseAlert { .. } | LinkEvent::NoiseEnded { .. }
            )
        })
        .map(|e| format!("{e:?}"))
        .collect()
}

/// A run of `(loud?, ms)` segments with the given tail; the alert log and the gate-quiet times.
fn run(tail_ms: u64, segments: &[(bool, u64)]) -> Vec<String> {
    let mut w = connected();
    set_tail(&mut w, tail_ms);
    for (is_loud, ms) in segments {
        if *is_loud {
            loud(&mut w, *ms);
        } else {
            quiet(&mut w, *ms);
        }
    }
    quiet(&mut w, 70_000);
    alert_log(&w)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]

    // spec: audio-monitoring/the-tail-never-changes-gates-or-alerts
    #[test]
    fn gate_changes_and_noise_alerts_are_the_same_for_every_tail(
        tail_steps in 20u64..=600,
        segments in proptest::collection::vec((any::<bool>(), 1u64..=40), 1..8),
    ) {
        let segments: Vec<(bool, u64)> =
            segments.into_iter().map(|(l, n)| (l, n * 100)).collect();
        prop_assert_eq!(run(tail_steps * 100, &segments), run(2_000, &segments));
    }

    // spec: audio-monitoring/audio-continues-after-the-last-loud-sample
    #[test]
    fn the_path_closes_exactly_at_the_last_loud_sample_plus_the_longer_of_tail_and_release(
        tail_steps in 20u64..=600,
        cry_steps in 10u64..=60,
    ) {
        let tail = tail_steps * 100;
        let mut w = connected();
        set_tail(&mut w, tail);
        let last_loud = cry(&mut w, cry_steps * 100);
        prop_assert_eq!(
            quiet_until_closed(&mut w, tail + 5_000),
            Some(last_loud + tail.max(2_000))
        );
    }
}
