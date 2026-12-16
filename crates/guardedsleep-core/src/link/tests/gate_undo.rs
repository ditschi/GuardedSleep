//! One-step undo of a parent's change of its own gate: the parent core keeps the previous values,
//! offers "Undo" while the status equals what the parent set, for at most 10 minutes, and sends
//! the previous values as an ordinary request (`parent-adjusts-sensitivity` D10, slice 9). Time is
//! the fake clock the tests hand in.

// aihealth: disable=primitive_obsession -- the helpers take gate values and a clock reading in ms, like the fake-clock tests they serve
use super::common::*;
use crate::link::*;
use crate::protocol::{DataMessage, DeviceStatus, Role};
use crate::time::MonoMs;

const TEN_MINUTES_MS: u64 = 600_000;

/// A parent whose baby reported 0.01 / 5 s at 1 500 ms.
fn parent_at_default() -> Link {
    let mut l = started(Role::Parent).0;
    l.trust_for_test();
    status(&mut l, at(1_500), 0.01, 5_000);
    l
}

fn status(l: &mut Link, now: MonoMs, threshold: f64, hold_ms: u64) -> Vec<LinkAction> {
    let s = DeviceStatus {
        noise_threshold: Some(threshold),
        noise_hold_ms: Some(hold_ms),
        ..DeviceStatus::default()
    };
    let mut out = Vec::new();
    clocked(l, now).on_peer_message(DataMessage::DeviceStatus(s), &mut out);
    out
}

fn request(l: &mut Link, now: MonoMs, threshold: f64, hold_ms: u64) {
    l.handle(
        now.as_millis(),
        LinkInput::RequestNoiseGate {
            threshold: Some(threshold),
            hold_ms: Some(hold_ms),
            window_ms: None,
        },
    );
}

/// This parent changed to these values at `now` and the baby confirmed 300 ms later.
fn change(l: &mut Link, now: MonoMs, threshold: f64, hold_ms: u64) -> Vec<bool> {
    request(l, now, threshold, hold_ms);
    undo_flags(&status(l, at(now.as_millis() + 300), threshold, hold_ms))
}

/// Every "Undo offered / gone" the actions carried, in order.
fn undo_flags(actions: &[LinkAction]) -> Vec<bool> {
    events(actions.to_vec())
        .into_iter()
        .filter_map(|e| match e {
            LinkEvent::NoiseGateUndo { available } => Some(available),
            _ => None,
        })
        .collect()
}

/// The `(threshold, hold_ms)` of every `set_noise_gate` the actions sent.
fn requests(actions: &[LinkAction]) -> Vec<(f64, u64)> {
    actions
        .iter()
        .filter_map(|a| match a {
            LinkAction::SendData { text, .. } if text.contains("set_noise_gate") => {
                let v: serde_json::Value = serde_json::from_str(text).ok()?;
                Some((v["threshold"].as_f64()?, v["hold_ms"].as_u64()?))
            }
            _ => None,
        })
        .collect()
}

fn undo(l: &mut Link, now: MonoMs) -> Vec<LinkAction> {
    l.handle(now.as_millis(), LinkInput::UndoNoiseGate)
}

/// Keeps the link alive, with the same values in its status, from `from` up to `until`.
fn idle_until(l: &mut Link, span: (u64, u64), values: (f64, u64)) -> Vec<LinkAction> {
    let (mut now, until) = span;
    let mut out = Vec::new();
    while now < until {
        now = (now + 30_000).min(until);
        l.keep_alive_for_test(now);
        out.extend(status(l, at(now), values.0, values.1));
        out.extend(l.handle(now, LinkInput::Tick));
    }
    out
}

// spec: audio-monitoring/undo-after-a-change
#[test]
fn undo_is_offered_once_the_change_is_applied() {
    let mut l = parent_at_default();
    assert_eq!(change(&mut l, at(2_000), 0.0316, 10_000), vec![true]);
}

// spec: audio-monitoring/undo-after-a-change
#[test]
fn undo_sends_the_previous_values_and_disappears_when_they_are_applied() {
    let mut l = parent_at_default();
    change(&mut l, at(2_000), 0.0316, 10_000);
    let sent = undo(&mut l, at(3_000));
    assert_eq!(requests(&sent), vec![(0.01, 5_000)]);
    assert_eq!(
        undo_flags(&status(&mut l, at(3_300), 0.01, 5_000)),
        vec![false]
    );
}

// spec: audio-monitoring/undo-after-the-baby-was-reset
#[test]
fn a_status_with_other_values_ends_undo() {
    let mut l = parent_at_default();
    change(&mut l, at(2_000), 0.0316, 10_000);
    // "Reset all parents": the baby's own values (0.02 / 3 s) come back in the status.
    assert_eq!(
        undo_flags(&status(&mut l, at(5_000), 0.02, 3_000)),
        vec![false]
    );
    assert_eq!(
        requests(&undo(&mut l, at(6_000))),
        Vec::<(f64, u64)>::new(),
        "nothing to undo"
    );
}

// spec: audio-monitoring/undo-is-one-step
#[test]
fn undo_returns_to_the_value_before_the_last_change_only() {
    let mut l = parent_at_default();
    change(&mut l, at(2_000), 0.0316, 10_000); // A to B
    change(&mut l, at(4_000), 0.1, 2_000); // B to C
    assert_eq!(requests(&undo(&mut l, at(6_000))), vec![(0.0316, 10_000)]);
}

// spec: audio-monitoring/undo-is-one-step
#[test]
fn after_an_undo_there_is_nothing_to_undo_again() {
    let mut l = parent_at_default();
    change(&mut l, at(2_000), 0.0316, 10_000);
    undo(&mut l, at(3_000));
    status(&mut l, at(3_300), 0.01, 5_000);
    assert_eq!(requests(&undo(&mut l, at(5_000))), Vec::<(f64, u64)>::new());
}

// spec: audio-monitoring/undo-expires
#[test]
fn undo_is_gone_ten_minutes_after_the_change_was_applied() {
    let mut l = parent_at_default();
    change(&mut l, at(2_000), 0.0316, 10_000); // applied at 2 300
    let values = (0.0316, 10_000);
    let applied = 2_300;
    let before = idle_until(&mut l, (3_000, applied + TEN_MINUTES_MS - 1), values);
    assert_eq!(
        undo_flags(&before),
        Vec::<bool>::new(),
        "offered at 599 999 ms"
    );
    let after = idle_until(
        &mut l,
        (applied + TEN_MINUTES_MS - 1, applied + TEN_MINUTES_MS),
        values,
    );
    assert_eq!(undo_flags(&after), vec![false]);
    let now = at(applied + TEN_MINUTES_MS + 1_000);
    assert_eq!(requests(&undo(&mut l, now)), Vec::<(f64, u64)>::new());
}

// spec: audio-monitoring/undo-does-not-survive-leaving
#[test]
fn leaving_the_run_ends_undo() {
    let mut l = parent_at_default();
    change(&mut l, at(2_000), 0.0316, 10_000);
    let out = l.handle(5_000, LinkInput::Stop);
    assert_eq!(undo_flags(&out), vec![false]);
}

// spec: audio-monitoring/undo-does-not-survive-leaving
#[test]
fn a_link_drop_ends_undo() {
    let mut l = parent_at_default();
    change(&mut l, at(2_000), 0.0316, 10_000);
    let out = l.lose_for_test();
    assert_eq!(undo_flags(&out), vec![false]);
}

// spec: audio-monitoring/undo-is-one-step
#[test]
fn a_newer_change_ends_the_undo_at_once_and_a_failed_one_leaves_none() {
    let mut l = parent_at_default();
    change(&mut l, at(2_000), 0.0316, 10_000); // A to B, undo offered
    request(&mut l, at(4_000), 0.1, 2_000); // B to C, pending
    assert_eq!(
        requests(&undo(&mut l, at(4_500))),
        Vec::<(f64, u64)>::new(),
        "gone while C is pending"
    );
    // C never arrives: its window runs out and it fails.
    idle_until(&mut l, (4_000, 16_000), (0.0316, 10_000));
    assert_eq!(
        requests(&undo(&mut l, at(16_500))),
        Vec::<(f64, u64)>::new(),
        "still gone after C failed"
    );
}

// spec: audio-monitoring/undo-after-a-change
#[test]
fn asking_for_the_values_it_has_offers_no_undo() {
    let mut l = parent_at_default();
    request(&mut l, at(2_000), 0.01, 5_000);
    assert_eq!(
        undo_flags(&status(&mut l, at(2_300), 0.01, 5_000)),
        Vec::<bool>::new()
    );
}

// spec: audio-monitoring/undo-does-not-survive-leaving
#[test]
fn undo_stays_gone_in_the_attempt_after_a_reconnect() {
    let mut l = parent_at_default();
    change(&mut l, at(2_000), 0.0316, 10_000);
    l.lose_for_test();
    let out = l.handle(9_000, LinkInput::NetworkAvailable);
    assert_eq!(undo_flags(&out), Vec::<bool>::new());
    assert_eq!(
        requests(&undo(&mut l, at(10_000))),
        Vec::<(f64, u64)>::new()
    );
}

// spec: audio-monitoring/undo-after-a-change
#[test]
fn an_undo_too_soon_after_the_change_is_refused_and_stays_offered() {
    let mut l = parent_at_default();
    change(&mut l, at(2_000), 0.0316, 10_000); // applied at 2 300
    let out = undo(&mut l, at(2_500)); // 500 ms after the request
    assert!(
        events(out).contains(&LinkEvent::NoiseGateRequestTooSoon),
        "refused"
    );
    assert_eq!(requests(&undo(&mut l, at(4_000))), vec![(0.01, 5_000)]);
}
