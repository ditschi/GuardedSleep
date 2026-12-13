//! The one range check of every noise gate change, local or from a parent (`parent-adjusts-
//! sensitivity` D1): the message parser and the baby's own `SetNoiseGate` both end here.

use super::constants::{MAX_NOISE_HOLD_MS, MIN_NOISE_HOLD_MS};
use crate::noise::{MAX_NOISE_THRESHOLD, MIN_NOISE_THRESHOLD};

/// The present fields of a gate change, all or nothing: `None` unless at least one field is
/// present and every present field is finite and inside the range the baby's own Settings accept.
pub(crate) fn validate_gate_params(
    threshold: Option<f64>,
    hold_ms: Option<u64>,
) -> Option<(Option<f64>, Option<u64>)> {
    if threshold.is_none() && hold_ms.is_none() {
        return None;
    }
    let threshold_ok =
        threshold.is_none_or(|t| (MIN_NOISE_THRESHOLD..=MAX_NOISE_THRESHOLD).contains(&t));
    let hold_ok = hold_ms.is_none_or(|h| (MIN_NOISE_HOLD_MS..=MAX_NOISE_HOLD_MS).contains(&h));
    (threshold_ok && hold_ok).then_some((threshold, hold_ms))
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
