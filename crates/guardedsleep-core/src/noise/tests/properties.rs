//! Properties of the gate over arbitrary sample sequences.

use proptest::prelude::*;

use super::hold::params;
use crate::noise::{GateChange, NoiseGate, RELEASE_MS};
use crate::time::MonoMs;

proptest! {
    /// Whatever came before, `hold` of continuous loud sound turns the gate loud within the
    /// hold plus one sample.
    #[test]
    fn continuous_loud_fires_within_hold_plus_a_sample(
        prefix in proptest::collection::vec((1u64..=1_000, 0.0f64..1.0), 0..200),
        hold_steps in 10u64..=150,
        gap in 1u64..=1_000,
    ) {
        let hold = hold_steps * 100;
        let mut g = NoiseGate::new(params(0.1, hold));
        let mut t = 0;
        for (dt, rms) in prefix {
            t += dt;
            g.sample(MonoMs::new(t), rms);
        }
        let start = t;
        t += gap;
        g.sample(MonoMs::new(t), 0.9);
        let mut now = t;
        while now < t + hold + 100 {
            now += 100;
            g.sample(MonoMs::new(now), 0.9);
        }
        prop_assert!(g.is_loud(), "start {start} end {now}");
    }

    /// The gate never turns loud before `hold` has passed since the noisy stretch started.
    #[test]
    fn never_loud_before_the_hold_since_the_stretch_started(
        samples in proptest::collection::vec((1u64..=1_500, any::<bool>()), 1..400),
        hold_steps in 10u64..=150,
    ) {
        let hold = hold_steps * 100;
        let mut g = NoiseGate::new(params(0.1, hold));
        let mut t = 0;
        let mut last_loud: Option<u64> = None;
        let mut stretch: Option<u64> = None;
        for (dt, loud) in samples {
            t += dt;
            if last_loud.is_none_or(|l| t - l >= RELEASE_MS) {
                stretch = None;
            }
            if loud {
                last_loud = Some(t);
                stretch.get_or_insert(t);
            }
            let c = g.sample(MonoMs::new(t), if loud { 0.9 } else { 0.0 });
            if matches!(c, Some(GateChange::Loud { .. })) {
                prop_assert!(t - stretch.unwrap_or(t) >= hold);
            }
        }
    }
}
