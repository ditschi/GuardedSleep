//! Properties of the gate over arbitrary sample sequences.

use proptest::prelude::*;

use super::hold::params;
use crate::noise::{GateChange, MAX_SAMPLE_COVER_MS, NoiseGate};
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

    /// The gate never turns loud before the loud time could have reached `hold`: the loud
    /// samples cover at most the time since the first one plus one sample cover (1 s).
    #[test]
    fn never_loud_before_the_loud_time_can_reach_the_hold(
        samples in proptest::collection::vec((1u64..=1_500, any::<bool>()), 1..400),
        hold_steps in 10u64..=150,
    ) {
        let hold = hold_steps * 100;
        let mut g = NoiseGate::new(params(0.1, hold));
        let mut t = 0;
        let mut first_loud: Option<u64> = None;
        for (dt, loud) in samples {
            t += dt;
            if loud {
                first_loud.get_or_insert(t);
            }
            let c = g.sample(MonoMs::new(t), if loud { 0.9 } else { 0.0 });
            match c {
                Some(GateChange::Loud { .. }) => {
                    let first = first_loud.unwrap_or(t);
                    prop_assert!(t - first + MAX_SAMPLE_COVER_MS >= hold);
                }
                Some(GateChange::Quiet) => first_loud = None,
                // The plain gate never re-reports.
                Some(GateChange::ReReport { .. }) | None => {}
            }
        }
    }
}
