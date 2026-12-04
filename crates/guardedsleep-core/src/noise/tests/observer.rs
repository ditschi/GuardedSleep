//! The observer sees the same transitions as the gate and reports where the stretch began.

use crate::noise::{GateChange, GateObserver, NoiseGate, ObservedChange};
use crate::time::MonoMs;

use super::hold::{T, params};

#[test]
fn reports_stretch_start_before_the_firing_sample() {
    let mut o = GateObserver::new(T, 500);
    assert_eq!(o.sample(1_000, 0.5), None);
    assert_eq!(o.sample(1_300, 0.5), None);
    assert_eq!(
        o.sample(1_500, 0.6),
        Some(ObservedChange::Loud {
            rms: 0.6,
            stretch_start_ms: 1_000
        })
    );
    assert!(o.is_loud());
}

#[test]
fn stretch_start_is_kept_when_the_gate_fires_late() {
    // One loud sample, a short gap, then a dense run: the loud cover reaches half the hold only
    // after the stretch lasted longer than the hold, so the gate fires well after it began.
    let mut o = GateObserver::new(T, 1_000);
    let mut fired = None;
    for i in 0..40u64 {
        let t = i * 100;
        let rms = if i == 0 || i >= 10 { 0.5 } else { 0.05 };
        if let Some(c) = o.sample(t, rms) {
            fired = Some((t, c));
            break;
        }
    }
    let (at, change) = fired.expect("gate fires");
    assert!(at > 1_000, "fired late at {at}");
    assert_eq!(
        change,
        ObservedChange::Loud {
            rms: 0.5,
            stretch_start_ms: 0
        }
    );
}

#[test]
fn matches_the_gate_on_the_same_inputs() {
    let mut g = NoiseGate::new(params(T, 300));
    let mut o = GateObserver::new(T, 300);
    for i in 0..120u64 {
        let t = i * 100;
        let rms = if (i / 15) % 2 == 0 { 0.4 } else { 0.01 };
        let gc = g.sample(MonoMs::new(t), rms);
        let oc = o.sample(t, rms);
        match (gc, oc) {
            (None, None) | (Some(GateChange::Quiet), Some(ObservedChange::Quiet)) => {}
            (Some(GateChange::Loud { rms: a }), Some(ObservedChange::Loud { rms: b, .. })) => {
                assert_eq!(a, b)
            }
            other => panic!("diverged at {t}: {other:?}"),
        }
    }
}

#[test]
fn restart_hold_and_set_params_follow_the_gate() {
    let mut o = GateObserver::new(T, 500);
    for t in [0, 100, 200, 300, 400, 500] {
        o.sample(t, 0.5);
    }
    assert!(o.is_loud());
    o.restart_hold(600);
    o.set_params(0.9, 500);
    // Not released at once; released after the release time without a loud sample.
    assert_eq!(o.sample(700, 0.1), None);
    assert_eq!(o.sample(2_600, 0.1), Some(ObservedChange::Quiet));
}
