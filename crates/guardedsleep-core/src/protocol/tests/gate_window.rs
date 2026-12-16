//! The window in `set_noise_gate` and in the status (`alarm-on-intermittent-crying`, slice 2).

use super::common::{parse, parse_status};
use crate::protocol::{DataMessage, encode_data_message};

fn request_window(text: &str) -> Option<Option<u64>> {
    match parse(&format!(
        r#"{{"type":"set_noise_gate","v":3,"hold_ms":5000,"window_ms":{text}}}"#
    )) {
        Some(DataMessage::SetNoiseGate { window_ms, .. }) => Some(window_ms),
        _ => None,
    }
}

fn status_window(text: &str) -> Option<Option<u64>> {
    match parse_status(&format!(
        r#","noise_threshold":0.05,"noise_window_ms":{text}"#
    )) {
        Some(DataMessage::DeviceStatus(s)) => Some(s.noise_window_ms),
        _ => None,
    }
}

// spec: link-supervision/request-with-a-window
#[test]
fn a_request_carries_its_window() {
    assert_eq!(request_window("10000"), Some(Some(10_000)));
    assert_eq!(request_window("60000"), Some(Some(60_000)));
}

// spec: link-supervision/request-without-a-window
#[test]
fn a_request_without_a_window_carries_none() {
    let m = parse(r#"{"type":"set_noise_gate","v":3,"hold_ms":5000}"#);
    assert!(matches!(
        m,
        Some(DataMessage::SetNoiseGate {
            window_ms: None,
            ..
        })
    ));
}

// spec: link-supervision/odd-window-values-rejected
#[test]
fn odd_window_values_reject_the_whole_request() {
    for odd in [
        "1e400",
        "-0.0",
        "5e-324",
        r#""20000""#,
        "60001",
        "1999",
        "10000.5",
        "-10000",
    ] {
        assert_eq!(request_window(odd), None, "{odd}");
    }
}

// spec: link-supervision/request-with-a-window
#[test]
fn a_window_in_the_request_is_encoded_and_survives_a_round_trip() {
    let msg = DataMessage::SetNoiseGate {
        threshold: None,
        hold_ms: Some(5_000),
        window_ms: Some(10_000),
    };
    let text = encode_data_message(&msg);
    assert!(text.contains("\"window_ms\":10000"), "{text}");
    assert_eq!(parse(&text), Some(msg));
}

#[test]
fn a_status_window_inside_the_range_is_read() {
    assert_eq!(status_window("2000"), Some(Some(2_000)));
    assert_eq!(status_window("60000"), Some(Some(60_000)));
}

// spec: link-supervision/status-window-out-of-range-is-ignored
#[test]
fn a_status_window_out_of_range_or_of_the_wrong_type_is_an_old_baby_not_a_rejected_status() {
    for odd in ["70000", "1999", r#""20000""#, "-0.0", "10000.5"] {
        assert_eq!(status_window(odd), Some(None), "{odd}");
    }
}

/// serde_json refuses `1e400` ("number out of range") before any field is looked at, so the whole
/// status is rejected, as for any other unparsable message; the field handling cannot ignore it.
#[test]
fn a_status_window_too_large_for_a_float_is_rejected_by_the_json_parser_as_a_whole() {
    assert_eq!(status_window("1e400"), None);
}
