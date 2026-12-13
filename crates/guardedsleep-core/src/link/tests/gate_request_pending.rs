//! The parent core's state of a request for its own gate: pending, applied after a status with
//! every requested value, failed after 11 000 ms, replaced by a newer request
//! (`parent-adjusts-sensitivity` D6, slice 7). Time is the fake clock the tests hand in.

use super::common::*;
use crate::link::*;
use crate::protocol::{DataMessage, DeviceStatus, Role};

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

fn request(l: &mut Link, now: u64, threshold: f64, hold_ms: u64) -> Vec<GateRequestState> {
    states(l.handle(
        now,
        LinkInput::RequestNoiseGate {
            threshold: Some(threshold),
            hold_ms: Some(hold_ms),
        },
    ))
}

/// The baby's status at `now` reports these values.
fn status(
    l: &mut Link,
    now: u64,
    threshold: Option<f64>,
    hold_ms: Option<u64>,
) -> Vec<GateRequestState> {
    let s = DeviceStatus {
        noise_threshold: threshold,
        noise_hold_ms: hold_ms,
        ..DeviceStatus::default()
    };
    let mut out = Vec::new();
    clocked(l, at(now)).on_peer_message(DataMessage::DeviceStatus(s), &mut out);
    states(out)
}

fn tick(l: &mut Link, now: u64) -> Vec<GateRequestState> {
    states(l.handle(now, LinkInput::Tick))
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn a_request_is_pending_until_the_status_arrives() {
    let mut l = connected_parent();
    assert_eq!(
        request(&mut l, 2_000, 0.0316, 10_000),
        vec![GateRequestState::Pending]
    );
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn a_request_is_still_pending_at_10_999_ms() {
    let mut l = connected_parent();
    request(&mut l, 2_000, 0.0316, 10_000);
    assert_eq!(tick(&mut l, 12_999), vec![]);
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn a_request_fails_at_11_000_ms_and_is_not_resent() {
    let mut l = connected_parent();
    request(&mut l, 2_000, 0.0316, 10_000);
    let out = l.handle(13_000, LinkInput::Tick);
    assert!(
        !out.iter().any(
            |a| matches!(a, LinkAction::SendData { text, .. } if text.contains("set_noise_gate"))
        ),
        "a failed request is never resent"
    );
    assert_eq!(states(out), vec![GateRequestState::Failed]);
    assert_eq!(tick(&mut l, 20_000), vec![], "failed is reported once");
}

// spec: audio-monitoring/confirmed-by-the-status
#[test]
fn a_matching_status_300_ms_later_confirms_the_request() {
    let mut l = connected_parent();
    request(&mut l, 2_000, 0.0316, 10_000);
    assert_eq!(
        status(&mut l, 2_300, Some(0.0316), Some(10_000)),
        vec![GateRequestState::Applied]
    );
    assert_eq!(tick(&mut l, 14_000), vec![], "nothing is left pending");
}

// spec: audio-monitoring/not-confirmed-failure
#[test]
fn a_status_with_other_values_leaves_the_request_pending() {
    let mut l = connected_parent();
    request(&mut l, 2_000, 0.0316, 10_000);
    assert_eq!(status(&mut l, 2_300, Some(0.01), Some(5_000)), vec![]);
    assert_eq!(tick(&mut l, 13_000), vec![GateRequestState::Failed]);
}

// spec: audio-monitoring/same-values-are-confirmed
#[test]
fn a_request_with_the_values_the_link_already_has_is_confirmed_by_the_equal_status() {
    let mut l = connected_parent();
    assert_eq!(status(&mut l, 1_500, Some(0.01), Some(5_000)), vec![]);
    assert_eq!(
        request(&mut l, 2_000, 0.01, 5_000),
        vec![GateRequestState::Pending]
    );
    assert_eq!(
        status(&mut l, 2_100, Some(0.01), Some(5_000)),
        vec![GateRequestState::Applied]
    );
}

// spec: audio-monitoring/a-newer-request-replaces-a-pending-one
#[test]
fn a_newer_request_replaces_a_pending_one() {
    let mut l = connected_parent();
    request(&mut l, 2_000, 0.02, 5_000);
    assert_eq!(
        request(&mut l, 3_000, 0.03, 6_000),
        vec![GateRequestState::Pending]
    );
    assert_eq!(
        status(&mut l, 3_200, Some(0.02), Some(5_000)),
        vec![],
        "the replaced request is not confirmed"
    );
    assert_eq!(
        status(&mut l, 3_400, Some(0.03), Some(6_000)),
        vec![GateRequestState::Applied]
    );
}

// spec: audio-monitoring/a-newer-request-replaces-a-pending-one
#[test]
fn the_window_of_the_newer_request_starts_at_its_own_send() {
    let mut l = connected_parent();
    request(&mut l, 2_000, 0.02, 5_000);
    request(&mut l, 3_000, 0.03, 6_000);
    assert_eq!(
        tick(&mut l, 13_999),
        vec![],
        "the first window does not apply"
    );
    assert_eq!(tick(&mut l, 14_000), vec![GateRequestState::Failed]);
}

// spec: audio-monitoring/older-baby-unit-without-a-hold-time
#[test]
fn a_status_without_a_hold_time_does_not_confirm_a_request_that_carries_one() {
    let mut l = connected_parent();
    request(&mut l, 2_000, 0.0316, 10_000);
    assert_eq!(status(&mut l, 2_300, Some(0.0316), None), vec![]);
    assert_eq!(tick(&mut l, 12_999), vec![]);
    assert_eq!(tick(&mut l, 13_000), vec![GateRequestState::Failed]);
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
        },
    ));
    assert_eq!(out, vec![GateRequestState::Pending]);
    assert_eq!(
        status(&mut l, 2_300, Some(0.0316), None),
        vec![GateRequestState::Applied]
    );
}

// spec: audio-monitoring/slider-value-round-trip
#[test]
fn a_slider_threshold_is_compared_as_the_baby_reports_it() {
    let mut l = connected_parent();
    // The slider position gives a long fraction; the baby reports it rounded to four places.
    let sent = 0.031_622_776_601_683_79;
    request(&mut l, 2_000, sent, 5_000);
    assert_eq!(
        status(&mut l, 2_300, Some(0.0316), Some(5_000)),
        vec![GateRequestState::Applied]
    );
}

// spec: link-supervision/parent-core-refuses-a-request-that-comes-too-soon
#[test]
fn a_request_500_ms_after_the_last_shows_too_soon_and_the_first_stays_pending() {
    let mut l = connected_parent();
    request(&mut l, 2_000, 0.02, 5_000);
    assert_eq!(
        request(&mut l, 2_500, 0.03, 6_000),
        vec![GateRequestState::TooSoon]
    );
    assert_eq!(
        status(&mut l, 2_700, Some(0.02), Some(5_000)),
        vec![GateRequestState::Applied],
        "the first request is the pending one"
    );
}
