//! A request whose values already hold is answered with the link's status all the same, so the
//! parent can confirm it (`parent-adjusts-sensitivity` D6, slice 7).

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::{deliver, params, status_text, trusted_hub};

/// Parent 0 asks for these values at 2 s; the status the baby answers with, if any.
fn answer(hub: &mut BabyHub, threshold: &str, hold_ms: u64) -> Option<String> {
    let text =
        format!(r#"{{"type":"set_noise_gate","v":3,"threshold":{threshold},"hold_ms":{hold_ms}}}"#);
    status_text(&deliver(hub, id(0), 2_000, &text), id(0))
}

// spec: audio-monitoring/same-values-are-confirmed
#[test]
fn a_request_with_the_values_the_link_already_has_is_answered_with_an_equal_status() {
    let mut hub = trusted_hub();
    let status = answer(&mut hub, "0.01", 5_000).expect("the baby answers even when unchanged");
    assert!(status.contains("\"noise_threshold\":0.01"), "{status}");
    assert!(status.contains("\"noise_hold_ms\":5000"), "{status}");
}

// spec: audio-monitoring/slider-value-round-trip
#[test]
fn thresholds_that_differ_by_less_than_the_reported_precision_still_get_a_status() {
    let mut hub = trusted_hub();
    // The gate changes by 0.00004, the status (four places) does not: the parent must still hear.
    let status = answer(&mut hub, "0.01004", 5_000).expect("the baby answers an equal status");
    assert!(status.contains("\"noise_threshold\":0.01"), "{status}");
}

// spec: link-supervision/untrusted-link-is-ignored-attack
#[test]
fn an_untrusted_peer_with_the_values_the_link_has_gets_no_status() {
    let mut hub = started_hub(2);
    tick(&mut hub, 1_000);
    trust(&mut hub, id(0));
    let (threshold, hold_ms) = params(&hub, 0);
    assert!(answer(&mut hub, &threshold.to_string(), hold_ms).is_none());
}
