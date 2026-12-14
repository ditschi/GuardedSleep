//! The hold and release times of the gate.

use crate::noise::{GateChange, GateParams, NoiseGate};
use crate::time::{DurationMs, MonoMs};

pub(super) const T: f64 = 0.2;

/// Gate parameters from a threshold and a hold time in milliseconds.
pub(super) fn params(threshold: f64, hold_ms: u64) -> GateParams {
    GateParams {
        threshold,
        hold: DurationMs::new(hold_ms),
        window: crate::noise::DEFAULT_WINDOW,
    }
}

/// Samples of one level every `step` ms from `from` (exclusive) up to and including `to`.
pub(super) struct Run {
    pub from: u64,
    pub to: u64,
    pub step: u64,
    pub rms: f64,
}

impl Run {
    pub(super) fn feed(&self, g: &mut NoiseGate) -> Vec<(u64, GateChange)> {
        let mut changes = Vec::new();
        let mut t = self.from + self.step;
        while t <= self.to {
            if let Some(c) = g.sample(MonoMs::new(t), self.rms) {
                changes.push((t, c));
            }
            t += self.step;
        }
        changes
    }
}

#[test]
fn fires_after_hold_and_releases_after_two_seconds() {
    let mut g = NoiseGate::new(params(T, 300));
    assert_eq!(g.sample(MonoMs::new(0), 0.5), None);
    // The loud time (100 + 200 ms) reaches the hold at the sample at 200 ms.
    assert_eq!(
        g.sample(MonoMs::new(200), 0.5),
        Some(GateChange::Loud { rms: 0.5 })
    );
    assert_eq!(g.sample(MonoMs::new(300), 0.6), None);
    assert_eq!(g.sample(MonoMs::new(400), 0.6), None);
    assert_eq!(g.sample(MonoMs::new(500), 0.1), None);
    assert_eq!(g.sample(MonoMs::new(2_399), 0.1), None);
    assert_eq!(g.sample(MonoMs::new(2_400), 0.1), Some(GateChange::Quiet));
    assert!(!g.is_loud());
}

#[test]
fn a_single_slam_does_not_fire() {
    let mut g = NoiseGate::new(params(T, 5_000));
    assert_eq!(g.sample(MonoMs::new(0), 0.9), None);
    let quiet = Run {
        from: 0,
        to: 20_000,
        step: 100,
        rms: 0.0,
    };
    assert!(quiet.feed(&mut g).is_empty());
    assert!(!g.is_loud());
}

#[test]
fn continuous_cry_fires_at_the_hold_and_not_before() {
    let mut g = NoiseGate::new(params(T, 5_000));
    let cry = Run {
        from: 0,
        to: 10_000,
        step: 100,
        rms: 0.5,
    };
    // The first sample at 100 ms covers 100 ms, so the loud time reaches 5 s at 5.0 s.
    assert_eq!(
        cry.feed(&mut g),
        vec![(5_000, GateChange::Loud { rms: 0.5 })]
    );
}

#[test]
fn continuous_sound_shorter_than_the_hold_does_not_fire() {
    let mut g = NoiseGate::new(params(T, 5_000));
    let short = Run {
        from: 0,
        to: 4_000,
        step: 100,
        rms: 0.5,
    };
    let quiet = Run {
        from: 4_000,
        to: 15_000,
        step: 100,
        rms: 0.0,
    };
    assert!(short.feed(&mut g).is_empty());
    assert!(quiet.feed(&mut g).is_empty());
}

#[test]
fn one_second_cadence_with_continuous_cry_fires() {
    let mut g = NoiseGate::new(params(T, 5_000));
    let ch = Run {
        from: 0,
        to: 10_000,
        step: 1_000,
        rms: 0.5,
    }
    .feed(&mut g);
    assert_eq!(ch.len(), 1);
    assert!(ch[0].0 <= 6_000, "{ch:?}");
}

#[test]
fn is_loud_follows_the_reported_changes() {
    let mut g = NoiseGate::new(params(T, 100));
    assert!(!g.is_loud());
    // The first sample covers 100 ms, which is the hold.
    assert!(matches!(
        g.sample(MonoMs::new(0), 0.5),
        Some(GateChange::Loud { .. })
    ));
    assert!(g.is_loud());
    assert_eq!(g.sample(MonoMs::new(200), 0.0), None);
    assert!(g.is_loud());
    assert_eq!(g.sample(MonoMs::new(2_100), 0.0), Some(GateChange::Quiet));
    assert!(!g.is_loud());
}

#[test]
fn the_reported_level_is_at_or_above_the_threshold() {
    let mut g = NoiseGate::new(params(T, 200));
    g.sample(MonoMs::new(0), 0.3);
    g.sample(MonoMs::new(100), 0.1);
    match g.sample(MonoMs::new(200), 0.25) {
        Some(GateChange::Loud { rms }) => assert!(rms >= T),
        other => panic!("{other:?}"),
    }
}

#[test]
fn non_finite_samples_are_silence() {
    let mut g = NoiseGate::new(params(T, 0));
    assert_eq!(g.sample(MonoMs::new(0), f64::NAN), None);
    assert_eq!(g.last_rms(), 0.0);
}
