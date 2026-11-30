//! Restarting the hold and changing the parameters of a running gate.

use super::hold::T;
use crate::noise::{GateChange, NoiseGate};

#[test]
fn restart_during_a_loud_gate_does_not_release_it_at_once() {
    let mut g = NoiseGate::new(T, 300);
    g.sample(0, 0.5);
    assert!(matches!(g.sample(300, 0.5), Some(GateChange::Loud { .. })));
    g.restart_hold(10_000);
    assert!(g.is_loud());
    assert_eq!(g.sample(10_100, 0.0), None);
    assert_eq!(g.sample(11_900, 0.0), None);
    assert_eq!(g.sample(12_000, 0.0), Some(GateChange::Quiet));
}

#[test]
fn restart_needs_a_fresh_hold() {
    let mut g = NoiseGate::new(T, 300);
    g.sample(0, 0.5);
    g.restart_hold(100);
    // 400 ms after the first loud sample, but the stretch starts over at the restart.
    assert_eq!(g.sample(400, 0.5), None);
    assert_eq!(g.sample(600, 0.5), None);
    assert!(matches!(g.sample(700, 0.5), Some(GateChange::Loud { .. })));
}

#[test]
fn live_parameter_change_keeps_state() {
    let mut g = NoiseGate::new(T, 300);
    g.sample(0, 0.5);
    g.set_params(T, 100);
    assert_eq!(g.sample(100, 0.5), Some(GateChange::Loud { rms: 0.5 }));
    g.set_params(0.9, 100);
    assert_eq!(g.sample(200, 0.5), None);
    assert_eq!(g.sample(2_300, 0.5), Some(GateChange::Quiet));
    g.set_params(T, 5_000);
    assert_eq!(g.sample(2_400, 0.5), None);
    assert_eq!(g.threshold(), T);
    assert_eq!(g.hold_ms(), 5_000);
}

#[test]
fn loud_state_is_not_reported_again_after_a_change() {
    let mut g = NoiseGate::new(T, 0);
    assert!(matches!(g.sample(0, 0.5), Some(GateChange::Loud { .. })));
    g.set_params(0.1, 1_000);
    assert_eq!(g.sample(100, 0.5), None);
}
