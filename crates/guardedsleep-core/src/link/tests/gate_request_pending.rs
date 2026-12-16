//! The parent core's state of a request for its own gate: pending, applied after a status with
//! every requested value, failed after 11 000 ms, replaced by a newer request
//! (`parent-adjusts-sensitivity` D6, slice 7). Time is the fake clock the tests hand in.

use super::common::*;
use crate::link::*;
use crate::protocol::{DataMessage, DeviceStatus, Role};
use crate::time::MonoMs;

fn connected_parent() -> Link {
    let mut l = started(Role::Parent).0;
    l.trust_for_test();
    l
}

/// The request states the actions carry, in order.
fn states(actions: Vec<LinkAction>) -> Vec<GateRequestState> {
    events(actions)
        .into_iter()
        .filter_map(|e| match e {
            LinkEvent::NoiseGateRequest { state } => Some(state),
            _ => None,
        })
        .collect()
}

/// The values of a request or of a status.
struct Values {
    threshold: Option<f64>,
    hold_ms: Option<u64>,
}

impl Values {
    fn both(threshold: f64, hold_ms: u64) -> Self {
        Values {
            threshold: Some(threshold),
            hold_ms: Some(hold_ms),
        }
    }

    fn threshold(threshold: f64) -> Self {
        Values {
            threshold: Some(threshold),
            hold_ms: None,
        }
    }
}

fn request(l: &mut Link, now: MonoMs, v: Values) -> Vec<GateRequestState> {
    states(l.handle(
        now.as_millis(),
        LinkInput::RequestNoiseGate {
            threshold: v.threshold,
            hold_ms: v.hold_ms,
            window_ms: None,
        },
    ))
}

/// The baby's status at `now` reports these values.
fn status(l: &mut Link, now: MonoMs, v: Values) -> Vec<GateRequestState> {
    let s = DeviceStatus {
        noise_threshold: v.threshold,
        noise_hold_ms: v.hold_ms,
        ..DeviceStatus::default()
    };
    let mut out = Vec::new();
    clocked(l, now).on_peer_message(DataMessage::DeviceStatus(s), &mut out);
    states(out)
}

fn tick(l: &mut Link, now: MonoMs) -> Vec<GateRequestState> {
    states(l.handle(now.as_millis(), LinkInput::Tick))
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn a_request_is_pending_until_the_status_arrives() {
    let mut l = connected_parent();
    assert_eq!(
        request(&mut l, at(2_000), Values::both(0.0316, 10_000)),
        vec![GateRequestState::Pending]
    );
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn a_request_is_still_pending_at_10_999_ms() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.0316, 10_000));
    assert_eq!(tick(&mut l, at(12_999)), vec![]);
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn a_request_fails_at_11_000_ms_and_is_not_resent() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.0316, 10_000));
    let out = l.handle(at(13_000).as_millis(), LinkInput::Tick);
    assert!(
        !out.iter().any(
            |a| matches!(a, LinkAction::SendData { text, .. } if text.contains("set_noise_gate"))
        ),
        "a failed request is never resent"
    );
    assert_eq!(states(out), vec![GateRequestState::Failed]);
    assert_eq!(tick(&mut l, at(20_000)), vec![], "failed is reported once");
}

// spec: audio-monitoring/confirmed-by-the-status
#[test]
fn a_matching_status_300_ms_later_confirms_the_request() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.0316, 10_000));
    assert_eq!(
        status(&mut l, at(2_300), Values::both(0.0316, 10_000)),
        vec![GateRequestState::Applied]
    );
    assert_eq!(tick(&mut l, at(14_000)), vec![], "nothing is left pending");
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn a_status_with_other_values_leaves_the_request_pending() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.0316, 10_000));
    assert_eq!(status(&mut l, at(2_300), Values::both(0.01, 5_000)), vec![]);
    assert_eq!(tick(&mut l, at(13_000)), vec![GateRequestState::Failed]);
}

// spec: audio-monitoring/same-values-are-confirmed
#[test]
fn a_request_with_the_values_the_link_already_has_is_confirmed_by_the_equal_status() {
    let mut l = connected_parent();
    status(&mut l, at(1_500), Values::both(0.01, 5_000));
    request(&mut l, at(2_000), Values::both(0.01, 5_000));
    let seen = status(&mut l, at(2_100), Values::both(0.01, 5_000));
    assert_eq!(seen, vec![GateRequestState::Applied]);
}

// spec: audio-monitoring/a-newer-request-replaces-a-pending-one
#[test]
fn a_newer_request_replaces_a_pending_one() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.02, 5_000));
    assert_eq!(
        request(&mut l, at(3_000), Values::both(0.03, 6_000)),
        vec![GateRequestState::Pending]
    );
    assert_eq!(
        status(&mut l, at(3_200), Values::both(0.02, 5_000)),
        vec![],
        "the replaced request is not confirmed"
    );
    assert_eq!(
        status(&mut l, at(3_400), Values::both(0.03, 6_000)),
        vec![GateRequestState::Applied]
    );
}

// spec: audio-monitoring/a-newer-request-replaces-a-pending-one
#[test]
fn the_window_of_the_newer_request_starts_at_its_own_send() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.02, 5_000));
    request(&mut l, at(3_000), Values::both(0.03, 6_000));
    assert_eq!(
        tick(&mut l, at(13_999)),
        vec![],
        "the first window does not apply"
    );
    assert_eq!(tick(&mut l, at(14_000)), vec![GateRequestState::Failed]);
}

// spec: audio-monitoring/older-baby-unit-without-a-hold-time
#[test]
fn a_status_without_a_hold_time_does_not_confirm_a_request_that_carries_one() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.0316, 10_000));
    assert_eq!(status(&mut l, at(2_300), Values::threshold(0.0316)), vec![]);
    assert_eq!(tick(&mut l, at(12_999)), vec![]);
    assert_eq!(tick(&mut l, at(13_000)), vec![GateRequestState::Failed]);
}

// spec: audio-monitoring/older-baby-unit-without-a-hold-time
#[test]
fn a_status_without_a_hold_time_confirms_a_threshold_only_request() {
    let mut l = connected_parent();
    let out = states(l.handle(
        2_000,
        LinkInput::RequestNoiseGate {
            threshold: Some(0.0316),
            hold_ms: None,
            window_ms: None,
        },
    ));
    assert_eq!(out, vec![GateRequestState::Pending]);
    assert_eq!(
        status(&mut l, at(2_300), Values::threshold(0.0316)),
        vec![GateRequestState::Applied]
    );
}

// spec: audio-monitoring/slider-value-round-trip
#[test]
fn a_slider_threshold_is_compared_as_the_baby_reports_it() {
    let mut l = connected_parent();
    // The slider position gives a long fraction; the baby reports it rounded to four places.
    let sent = 0.031_622_776_601_683_79;
    request(&mut l, at(2_000), Values::both(sent, 5_000));
    assert_eq!(
        status(&mut l, at(2_300), Values::both(0.0316, 5_000)),
        vec![GateRequestState::Applied]
    );
}

// spec: link-supervision/parent-core-refuses-a-request-that-comes-too-soon
#[test]
fn a_request_500_ms_after_the_last_shows_too_soon_and_the_first_stays_pending() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.02, 5_000));
    let out = l.handle(
        2_500,
        LinkInput::RequestNoiseGate {
            threshold: Some(0.03),
            hold_ms: Some(6_000),
            window_ms: None,
        },
    );
    assert!(events(out).contains(&LinkEvent::NoiseGateRequestTooSoon));
    assert_eq!(
        status(&mut l, at(2_700), Values::both(0.02, 5_000)),
        vec![GateRequestState::Applied],
        "the first request is the pending one"
    );
}

// spec: audio-monitoring/status-lost-after-a-successful-change
#[test]
fn a_failed_request_becomes_applied_when_a_later_status_carries_its_values() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.0316, 10_000));
    assert_eq!(tick(&mut l, at(13_000)), vec![GateRequestState::Failed]);
    assert_eq!(
        status(&mut l, at(20_000), Values::both(0.0316, 10_000)),
        vec![GateRequestState::Applied]
    );
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn a_request_that_could_not_be_sent_fails_at_once_and_starts_no_timer() {
    let mut l = started(Role::Parent).0;
    assert_eq!(
        request(&mut l, at(2_000), Values::both(0.02, 5_000)),
        vec![GateRequestState::Failed]
    );
    l.trust_for_test();
    assert_eq!(
        request(&mut l, at(2_100), Values::both(0.03, 6_000)),
        vec![GateRequestState::Pending],
        "no too-soon after a request that was never sent"
    );
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn a_request_that_could_not_be_sent_drops_the_older_pending_one() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.02, 5_000));
    l.trust.proof_due = Some(1_000_000);
    assert_eq!(
        request(&mut l, at(4_000), Values::both(0.03, 6_000)),
        vec![GateRequestState::Failed]
    );
    assert_eq!(
        status(&mut l, at(4_500), Values::both(0.02, 5_000)),
        vec![],
        "the stale request must not flip to applied"
    );
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn stopping_fails_a_pending_request_and_a_new_run_starts_without_one() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.02, 5_000));
    assert_eq!(
        states(l.handle(3_000, LinkInput::Stop)),
        vec![GateRequestState::Failed]
    );
    l.handle(4_000, LinkInput::Start { entropy: 9 });
    assert_eq!(
        status(&mut l, at(4_500), Values::both(0.02, 5_000)),
        vec![],
        "an old status does not confirm a request of the run before"
    );
}

// spec: audio-monitoring/a-newer-request-replaces-a-pending-one
#[test]
fn a_newer_request_replaces_a_failed_one() {
    let mut l = connected_parent();
    request(&mut l, at(2_000), Values::both(0.02, 5_000));
    tick(&mut l, at(13_000));
    request(&mut l, at(14_000), Values::both(0.03, 6_000));
    assert_eq!(
        status(&mut l, at(14_500), Values::both(0.02, 5_000)),
        vec![]
    );
}

/// A request for hold 5000 and window 10000 at 2 s.
fn window_request(l: &mut Link) -> Vec<LinkAction> {
    l.handle(
        2_000,
        LinkInput::RequestNoiseGate {
            threshold: None,
            hold_ms: Some(5_000),
            window_ms: Some(10_000),
        },
    )
}

// spec: link-supervision/request-with-a-window
#[test]
fn a_request_carries_its_window_to_the_wire() {
    let mut l = connected_parent();
    let out = window_request(&mut l);
    assert!(
        out.iter()
            .any(|a| matches!(a, LinkAction::SendData { text, .. }
            if text.contains("set_noise_gate") && text.contains("\"window_ms\":10000"))),
        "{out:?}"
    );
}

// spec: link-supervision/request-with-a-window
#[test]
fn a_status_without_the_window_does_not_confirm_a_request_with_one() {
    let mut l = connected_parent();
    window_request(&mut l);
    let status_with = |window: Option<u64>| DeviceStatus {
        noise_hold_ms: Some(5_000),
        noise_window_ms: window,
        ..DeviceStatus::default()
    };
    let mut out = Vec::new();
    clocked(&mut l, at(2_300))
        .on_peer_message(DataMessage::DeviceStatus(status_with(None)), &mut out);
    assert_eq!(states(out), vec![]);
    let mut out = Vec::new();
    clocked(&mut l, at(2_600)).on_peer_message(
        DataMessage::DeviceStatus(status_with(Some(20_000))),
        &mut out,
    );
    assert_eq!(states(out), vec![]);
    let mut out = Vec::new();
    clocked(&mut l, at(2_900)).on_peer_message(
        DataMessage::DeviceStatus(status_with(Some(10_000))),
        &mut out,
    );
    assert_eq!(states(out), vec![GateRequestState::Applied]);
}

// spec: link-supervision/old-baby-device
#[test]
fn a_status_without_the_window_leaves_the_parent_sending_no_window() {
    let mut l = connected_parent();
    let mut out = Vec::new();
    let old = DeviceStatus {
        noise_hold_ms: Some(5_000),
        ..DeviceStatus::default()
    };
    clocked(&mut l, at(1_500)).on_peer_message(DataMessage::DeviceStatus(old), &mut out);
    let sent = l.handle(
        2_000,
        LinkInput::RequestNoiseGate {
            threshold: Some(0.05),
            hold_ms: Some(5_000),
            window_ms: None,
        },
    );
    assert!(
        sent.iter()
            .any(|a| matches!(a, LinkAction::SendData { text, .. }
            if text.contains("set_noise_gate") && !text.contains("window_ms"))),
        "{sent:?}"
    );
}
