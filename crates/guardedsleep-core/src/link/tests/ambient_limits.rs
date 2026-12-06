//! The measurement is limited (`adapt-alert-volume-to-surroundings`, requirement "Measurement
//! requests are limited"): once per event, once per 60 s, never for a message that did not come
//! over the verified link, never for a soft start.

use super::ambient_scene::{Scene, live};
use super::common::*;
use crate::link::*;

#[test]
// spec: parent-alerts/one-request-per-event
fn noise_messages_that_keep_arriving_ask_once() {
    let mut s = Scene::adapting();
    s.noise(0);
    s.run_to(1_000);
    s.input(LinkInput::AmbientFrames {
        values: live(0.002),
    });
    // Loud reports every 5 s for two minutes, before and after the answer.
    s.run_to(120_000);
    assert_eq!(s.requests(), vec![0]);
}

#[test]
// spec: parent-alerts/one-request-per-event
fn a_second_noise_message_while_the_first_waits_asks_once() {
    let mut s = Scene::adapting();
    s.noise(0);
    s.run_to(900);
    s.noise(1_000);
    s.run_to(3_000);
    assert_eq!(s.requests(), vec![0]);
}

/// A new event at `at` ms after a request at 0 ms (the limiter is set as the request left it).
fn second_event(at_ms: u64) -> Scene {
    let mut s = Scene::adapting();
    s.l.watch.ambient.last_request = Some(0);
    s.noise(at_ms);
    s.run_to(at_ms + 3_000);
    s
}

#[test]
// spec: parent-alerts/sixty-seconds-between-requests
fn a_new_event_at_59_999_ms_asks_nothing_and_uses_the_fixed_level() {
    let s = second_event(59_999);
    assert_eq!(s.requests(), Vec::<u64>::new());
    assert_eq!(s.sound_due(), vec![59_999]);
}

#[test]
// spec: parent-alerts/sixty-seconds-between-requests
fn a_new_event_at_60_000_ms_asks() {
    let s = second_event(60_000);
    assert_eq!(s.requests(), vec![60_000]);
}

#[test]
// spec: parent-alerts/replayed-noise-message-failure
fn a_noise_message_that_comes_by_the_mailbox_starts_nothing_and_asks_nothing() {
    let (l, actions) = started(Role::Parent);
    let id = actions
        .iter()
        .find_map(|a| match a {
            LinkAction::OpenMailbox { id, .. } => Some(*id),
            _ => None,
        })
        .expect("a mailbox opens");
    let mut s = Scene::with_link(l);
    let captured = serde_json::to_string(&alert_message(at(0), false)).expect("json");
    // The same captured message twice: not a sealed envelope of this run, so it is dropped.
    for _ in 0..2 {
        s.input(LinkInput::MailboxFrame {
            id,
            bytes: captured.clone(),
        });
    }
    s.run_to(5_000);
    assert_eq!(s.requests(), Vec::<u64>::new());
    assert_eq!(s.vibration_due(), Vec::<u64>::new());
    assert_eq!(s.sound_due(), Vec::<u64>::new());
}

#[test]
// spec: parent-alerts/soft-start-never-measures
fn a_pause_that_ends_with_noise_starts_the_sound_at_the_minimum_without_a_request() {
    // A 10-minute pause, then 60 s of loud time in a row from 120 s: the pause ends by
    // breakthrough and a soft alert starts. Its sound waits for loud time, then starts at the
    // minimum step although the fixed step is 3.
    let mut s = Scene::adapting();
    s.input(LinkInput::SetFixedStartLevel { step: 3 });
    s.input(LinkInput::StartPause {
        duration_ms: 600_000,
        undo_extended: false,
    });
    s.noise(120_000);
    s.run_to(240_000);
    assert!(!s.sound_due().is_empty(), "the soft alert's sound started");
    assert_eq!(s.requests(), Vec::<u64>::new());
    assert_eq!(s.steps().first().map(|(_, i)| *i), Some(0));
}
