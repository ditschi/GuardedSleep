//! A request whose values already hold is answered with the link's status all the same, so the
//! parent can confirm it (`parent-adjusts-sensitivity` D6, slice 7).

use super::super::test_support::*;
use super::remote_gate::{deliver, status_text, trusted_hub};

// spec: audio-monitoring/same-values-are-confirmed
#[test]
fn a_request_with_the_values_the_link_already_has_is_answered_with_an_equal_status() {
    let mut hub = trusted_hub();
    let out = deliver(
        &mut hub,
        id(0),
        2_000,
        r#"{"type":"set_noise_gate","v":3,"threshold":0.01,"hold_ms":5000}"#,
    );
    let status = status_text(&out, id(0)).expect("the baby answers even when nothing changed");
    assert!(status.contains("\"noise_threshold\":0.01"), "{status}");
    assert!(status.contains("\"noise_hold_ms\":5000"), "{status}");
}
