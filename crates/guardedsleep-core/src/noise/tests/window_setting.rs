//! The window W as a gate value: its range, the pair rule and the stored-hold resolver
//! (`alarm-on-intermittent-crying`, slice 2).

use crate::noise::{GateChangeRequest, StoredGate, resolve_gate_change, validate_gate_params};

/// The window to store for a change of `hold` and `window` on a link that stores `stored`
/// (hold, window), in ms.
fn resolve(stored: (u64, u64), hold: Option<u64>, window: Option<u64>) -> Option<u64> {
    resolve_gate_change(
        StoredGate {
            hold_ms: stored.0,
            window_ms: stored.1,
        },
        GateChangeRequest {
            hold_ms: hold,
            window_ms: window,
        },
    )
}

// spec: audio-monitoring/window-of-twice-the-hold-time-is-accepted
#[test]
fn a_window_of_twice_the_hold_time_is_accepted() {
    assert!(validate_gate_params(None, Some(5_000), Some(10_000)).is_some());
    assert!(validate_gate_params(None, Some(15_000), Some(30_000)).is_some());
}

// spec: audio-monitoring/window-below-twice-the-hold-time-is-rejected
#[test]
fn a_window_below_twice_the_hold_time_is_rejected_as_a_whole() {
    assert!(validate_gate_params(Some(0.05), Some(5_000), Some(9_000)).is_none());
    assert!(validate_gate_params(None, Some(15_000), Some(29_000)).is_none());
}

// spec: audio-monitoring/window-range
#[test]
fn the_window_runs_from_2000_to_60000_ms() {
    assert!(validate_gate_params(None, None, Some(2_000)).is_some());
    assert!(validate_gate_params(None, None, Some(60_000)).is_some());
    assert!(validate_gate_params(None, None, Some(1_999)).is_none());
    assert!(validate_gate_params(None, None, Some(60_001)).is_none());
}

// spec: audio-monitoring/window-below-twice-the-stored-hold-time-is-rejected
#[test]
fn a_window_alone_is_checked_against_the_stored_hold_time() {
    assert_eq!(resolve((5_000, 20_000), None, Some(9_000)), None);
    assert_eq!(resolve((5_000, 20_000), None, Some(10_000)), Some(10_000));
}

// spec: audio-monitoring/hold-time-raised-above-half-the-window
#[test]
fn a_hold_alone_raises_a_too_small_window_to_twice_the_hold_and_never_lowers_it() {
    assert_eq!(resolve((5_000, 20_000), Some(15_000), None), Some(30_000));
    assert_eq!(resolve((5_000, 20_000), Some(10_000), None), Some(20_000));
    assert_eq!(resolve((15_000, 30_000), Some(1_000), None), Some(30_000));
}

// spec: audio-monitoring/window-below-twice-the-hold-time-is-rejected
#[test]
fn a_pair_is_checked_against_each_other_not_against_the_stored_values() {
    assert_eq!(resolve((5_000, 20_000), Some(15_000), Some(20_000)), None);
    assert_eq!(
        resolve((15_000, 30_000), Some(2_000), Some(4_000)),
        Some(4_000)
    );
}
