//! The one range check of a noise gate change (`parent-adjusts-sensitivity` D1).

use crate::noise::validate_gate_params;

// spec: audio-monitoring/threshold-boundaries
#[test]
fn the_threshold_boundaries_are_inclusive() {
    assert!(validate_gate_params(Some(0.0015), None).is_some());
    assert!(validate_gate_params(Some(1.0), None).is_some());
    assert!(validate_gate_params(Some(0.0014), None).is_none());
    assert!(validate_gate_params(Some(1.0001), None).is_none());
}

// spec: audio-monitoring/hold-boundaries
#[test]
fn the_hold_boundaries_are_inclusive() {
    assert!(validate_gate_params(None, Some(1_000)).is_some());
    assert!(validate_gate_params(None, Some(15_000)).is_some());
    assert!(validate_gate_params(None, Some(999)).is_none());
    assert!(validate_gate_params(None, Some(15_001)).is_none());
}

// spec: audio-monitoring/one-field-out-of-range-rejects-the-whole-request
#[test]
fn one_field_out_of_range_rejects_both() {
    assert!(validate_gate_params(Some(0.05), Some(20_000)).is_none());
    assert!(validate_gate_params(Some(f64::NAN), Some(5_000)).is_none());
    assert!(validate_gate_params(Some(f64::INFINITY), None).is_none());
}

// spec: audio-monitoring/empty-request-is-rejected
#[test]
fn an_empty_request_is_rejected() {
    assert!(validate_gate_params(None, None).is_none());
}
