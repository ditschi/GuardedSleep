//! What a `set_noise_gate` request may carry: the range, strict number types and a size bound, all
//! or nothing, through the hub's own link (`parent-adjusts-sensitivity`, slice 5).

use proptest::prelude::*;

use super::super::test_support::*;
use super::super::*;
use super::remote_gate::{deliver, params, status_text, trusted_hub};
use crate::link::LinkInput;

/// The gate of link 0 after the request `body` (the fields after `"v":3`) arrived at 2 s, and
/// whether the link answered with a status.
fn after(body: &str) -> ((f64, u64), bool) {
    let mut hub = trusted_hub();
    let text = format!(r#"{{"type":"set_noise_gate","v":3{body}}}"#);
    let out = deliver(&mut hub, id(0), 2_000, &text);
    (params(&hub, 0), status_text(&out, id(0)).is_some())
}

/// The gate `trusted_hub` starts every link with.
const START: (f64, u64) = (0.01, 5_000);

/// One field's two inclusive ends are applied (and answered), the values just outside are not.
fn assert_bounds(field: &str, ends: [(&str, (f64, u64)); 2], outside: [&str; 2]) {
    let at = |v: &str| after(&format!(r#","{field}":{v}"#));
    for (text, applied) in ends {
        assert_eq!(at(text), (applied, true), "{field} {text}");
    }
    for text in outside {
        assert_eq!(at(text), (START, false), "{field} {text}");
    }
}

// spec: audio-monitoring/threshold-boundaries
#[test]
fn the_baby_applies_threshold_0_0015_and_1_and_rejects_0_0014_and_1_0001() {
    let ends = [("0.0015", (0.0015, 5_000)), ("1.0", (1.0, 5_000))];
    assert_bounds("threshold", ends, ["0.0014", "1.0001"]);
}

// spec: audio-monitoring/hold-boundaries
#[test]
fn the_baby_applies_hold_1000_and_15000_and_rejects_999_and_15001() {
    let ends = [("1000", (0.01, 1_000)), ("15000", (0.01, 15_000))];
    assert_bounds("hold_ms", ends, ["999", "15001"]);
}

// spec: audio-monitoring/one-field-out-of-range-rejects-the-whole-request
#[test]
fn a_valid_threshold_with_hold_20000_applies_neither_value() {
    assert_eq!(
        after(r#","threshold":0.0316,"hold_ms":20000"#),
        (START, false)
    );
    assert_eq!(after(r#","threshold":2.0,"hold_ms":3000"#), (START, false));
}

// spec: audio-monitoring/empty-request-is-rejected
#[test]
fn a_request_with_neither_field_changes_nothing_and_gets_no_status() {
    assert_eq!(after(""), (START, false));
    assert_eq!(after(r#","tail_ms":5000"#), (START, false));
}

// spec: audio-monitoring/value-that-is-not-a-finite-number
#[test]
fn a_value_that_is_not_a_finite_number_is_dropped_silently() {
    for body in [
        r#","threshold":null"#,
        r#","hold_ms":null"#,
        r#","threshold":null,"hold_ms":5000"#,
        r#","threshold":"0.0316""#,
        r#","hold_ms":"5000""#,
        r#","threshold":NaN"#,
        r#","threshold":Infinity"#,
        r#","threshold":-Infinity"#,
        r#","threshold":1e400"#,
        r#","hold_ms":1e400"#,
    ] {
        assert_eq!(after(body), (START, false), "{body}");
    }
}

// spec: link-supervision/subnormal-and-negative-zero
#[test]
fn a_subnormal_number_negative_zero_or_1e400_is_rejected() {
    for body in [
        r#","threshold":5e-324"#,
        r#","threshold":-0.0"#,
        r#","threshold":1e400"#,
        r#","hold_ms":5e-324"#,
        r#","hold_ms":-0.0"#,
        r#","hold_ms":1e400"#,
        r#","threshold":0.0316,"hold_ms":-0.0"#,
    ] {
        assert_eq!(after(body), (START, false), "{body}");
    }
}

// spec: audio-monitoring/oversized-message
#[test]
fn a_frame_larger_than_the_message_bound_is_dropped_before_parsing() {
    // Valid in every other respect: an unknown field carries the bytes.
    let padding = "a".repeat(64 * 1024);
    let body = format!(r#","threshold":0.0316,"hold_ms":10000,"future":"{padding}""#);
    assert_eq!(after(&body), (START, false));
}

// spec: audio-monitoring/oversized-message
#[test]
fn a_small_message_with_an_unknown_field_is_still_taken() {
    assert_eq!(
        after(r#","threshold":0.0316,"future":{"a":[1]}"#),
        ((0.0316, 5_000), true)
    );
}

// spec: link-supervision/message-shape-and-golden-vectors
#[test]
fn a_threshold_keeps_every_digit_it_travelled_with() {
    // Found by the property below: a parser that is off by one unit in the last place would make
    // "applied" (the status equals the request as sent) fail for a legal value.
    let ((threshold, _), _) = after(r#","threshold":0.09574639553242943"#);
    assert_eq!(threshold, 0.09574639553242943);
}

/// A JSON number as it travels; a non-finite one has no JSON form and becomes `null`.
fn json_number(n: f64) -> String {
    serde_json::to_string(&n).expect("a float serializes")
}

fn gate_request() -> impl Strategy<Value = (Option<f64>, Option<u64>)> {
    let threshold = prop_oneof![
        Just(0.0015),
        Just(1.0),
        Just(0.0014),
        Just(1.0001),
        Just(-0.0),
        Just(f64::NAN),
        Just(f64::INFINITY),
        Just(f64::MIN_POSITIVE / 2.0),
        0.0..2.0f64,
        any::<f64>(),
    ];
    let hold = prop_oneof![
        Just(999u64),
        Just(1_000),
        Just(15_000),
        Just(15_001),
        0u64..30_000,
        any::<u64>(),
    ];
    (proptest::option::of(threshold), proptest::option::of(hold))
}

proptest! {
    // spec: link-supervision/message-shape-and-golden-vectors
    /// For any message, the link's gate is what the local `SetNoiseGate` input gives: one rule.
    #[test]
    fn the_links_gate_equals_the_local_set_noise_gate_result((threshold, hold_ms) in gate_request()) {
        let mut body = String::new();
        if let Some(t) = threshold {
            body += &format!(r#","threshold":{}"#, json_number(t));
        }
        if let Some(h) = hold_ms {
            body += &format!(r#","hold_ms":{h}"#);
        }
        let (remote, _) = after(&body);

        // The local path takes both fields; an absent one stays as it is.
        let mut local = trusted_hub();
        local.handle(
            2_000,
            HubInput::Shared {
                input: LinkInput::SetNoiseGate {
                    threshold: threshold.unwrap_or(START.0),
                    hold_ms: hold_ms.unwrap_or(START.1),
                },
            },
        );
        prop_assert_eq!(remote, params(&local, 0));
    }
}
