//! The parent core sends a gate request at most once per 1 000 ms and refuses an earlier one
//! without sending it (`parent-adjusts-sensitivity` D5, slice 6). What the parent shows for the
//! refusal belongs to slice 7.

use super::common::*;
use crate::link::*;
use crate::protocol::Role;

fn connected_parent() -> Link {
    let mut l = started(Role::Parent).0;
    l.trust_for_test();
    l
}

/// How many gate requests the parent puts on the DataChannel for one input at `now`.
fn request(l: &mut Link, now: u64, threshold: f64) -> usize {
    l.handle(
        now,
        LinkInput::RequestNoiseGate {
            threshold: Some(threshold),
            hold_ms: Some(5_000),
            window_ms: None,
        },
    )
    .iter()
    .filter(|a| matches!(a, LinkAction::SendData { text, .. } if text.contains("set_noise_gate")))
    .count()
}

// spec: link-supervision/parent-core-refuses-a-request-that-comes-too-soon
#[test]
fn a_request_500_ms_after_the_last_is_not_sent() {
    let mut l = connected_parent();
    assert_eq!(request(&mut l, 2_000, 0.02), 1);
    assert_eq!(request(&mut l, 2_500, 0.03), 0);
}

// spec: link-supervision/parent-core-refuses-a-request-that-comes-too-soon
#[test]
fn a_request_999_ms_after_the_last_is_not_sent_and_starts_no_timer() {
    let mut l = connected_parent();
    assert_eq!(request(&mut l, 2_000, 0.02), 1);
    assert_eq!(request(&mut l, 2_999, 0.03), 0);
    assert_eq!(
        request(&mut l, 3_000, 0.04),
        1,
        "the refusal moved no timer"
    );
}

// spec: link-supervision/parent-core-refuses-a-request-that-comes-too-soon
#[test]
fn a_request_1000_ms_after_the_last_is_sent() {
    let mut l = connected_parent();
    assert_eq!(request(&mut l, 2_000, 0.02), 1);
    assert_eq!(request(&mut l, 3_000, 0.03), 1);
}

// spec: link-supervision/parent-core-refuses-a-request-that-comes-too-soon
#[test]
fn an_out_of_range_request_sends_nothing_and_starts_no_timer() {
    let mut l = connected_parent();
    assert_eq!(request(&mut l, 2_000, 0.0001), 0);
    assert_eq!(request(&mut l, 2_100, 0.02), 1);
}
