//! `is_risky_gate`: the warning lines of `parent-adjusts-sensitivity` D3, strictly "above".

use crate::noise::is_risky_gate;

// spec: audio-monitoring/least-sensitive-value-is-allowed-with-a-warning
#[test]
fn a_threshold_above_minus_30_dbfs_is_risky() {
    // -15 dBFS is the spec's example; 0.0317 is just above the line 10^(-30/20) = 0.031623.
    assert!(is_risky_gate(0.1778, 5_000));
    assert!(is_risky_gate(0.0317, 5_000));
}

// spec: audio-monitoring/least-sensitive-value-is-allowed-with-a-warning
#[test]
fn a_hold_above_10_s_is_risky() {
    assert!(is_risky_gate(0.01, 10_001));
    assert!(is_risky_gate(0.01, 15_000));
}

// spec: audio-monitoring/least-sensitive-value-is-allowed-with-a-warning
#[test]
fn the_lines_themselves_and_quiet_values_are_not_risky() {
    // The slider's -30 dBFS travels as 0.0316 (below the line), and 10 s is not above 10 s.
    assert!(!is_risky_gate(0.0316, 10_000));
    assert!(!is_risky_gate(0.0015, 1_000));
    assert!(!is_risky_gate(0.0018, 5_000), "-55 dBFS shows no warning");
}

// spec: audio-monitoring/least-sensitive-value-is-allowed-with-a-warning
#[test]
fn a_threshold_exactly_on_the_line_is_not_risky() {
    // 10^(-30/20), the line itself: only "above" warns.
    assert!(!is_risky_gate(0.031_622_776_601_683_8, 5_000));
}
