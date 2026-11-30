//! Bursty sound: what counts as a noisy stretch and what does not.

use super::hold::{Run, T, params};
use crate::noise::NoiseGate;
use crate::time::MonoMs;

#[test]
fn a_three_second_coughing_fit_then_quiet_does_not_fire() {
    let mut g = NoiseGate::new(params(T, 5_000));
    // Cough bursts: 200 ms loud, 100 ms pause.
    let mut t = 0;
    while t < 3_000 {
        g.sample(MonoMs::new(t), 0.6);
        g.sample(MonoMs::new(t + 100), 0.6);
        g.sample(MonoMs::new(t + 200), 0.0);
        t += 300;
    }
    let quiet = Run {
        from: t,
        to: t + 15_000,
        step: 100,
        rms: 0.0,
    };
    assert!(quiet.feed(&mut g).is_empty());
    assert!(!g.is_loud());
}

#[test]
fn talking_with_half_second_pauses_fires() {
    let mut g = NoiseGate::new(params(T, 5_000));
    let mut fired = None;
    let mut t = 0;
    // 1 s of speech, 0.5 s pause, for 6 s.
    while t < 6_000 {
        for k in 0..15 {
            let rms = if k < 10 { 0.5 } else { 0.0 };
            if g.sample(MonoMs::new(t + k * 100), rms).is_some() {
                fired = Some(t + k * 100);
            }
        }
        t += 1_500;
    }
    assert!(fired.is_some_and(|f| f <= 6_100), "{fired:?}");
}

#[test]
fn knocks_below_half_coverage_do_not_fire() {
    let mut g = NoiseGate::new(params(T, 5_000));
    // 100 ms knock every 300 ms: a third of every window.
    let mut t = 0;
    while t < 60_000 {
        assert_eq!(g.sample(MonoMs::new(t), 0.9), None, "at {t}");
        g.sample(MonoMs::new(t + 100), 0.0);
        g.sample(MonoMs::new(t + 200), 0.0);
        t += 300;
    }
}

#[test]
fn dense_knocking_over_half_the_window_fires() {
    let mut g = NoiseGate::new(params(T, 5_000));
    let mut fired = false;
    let mut t = 0;
    while t < 20_000 {
        fired |= g.sample(MonoMs::new(t), 0.9).is_some();
        g.sample(MonoMs::new(t + 100), 0.0);
        t += 200;
    }
    assert!(fired);
}

#[test]
fn a_tv_third_of_the_time_does_not_delay_a_cry() {
    let mut g = NoiseGate::new(params(T, 5_000));
    // A minute of TV: loud for the first 3 s of every 9 s, never a 2 s gap shorter than 6 s.
    let mut t = 0;
    let mut fired_in_tv = false;
    while t < 60_000 {
        let rms = if t % 9_000 < 3_000 { 0.5 } else { 0.0 };
        fired_in_tv |= g.sample(MonoMs::new(t), rms).is_some();
        t += 100;
    }
    assert!(!fired_in_tv);
    // Then the child cries continuously: loud no later than hold + one sample.
    let cry = Run {
        from: 60_000 - 100,
        to: 60_000 + 5_100,
        step: 100,
        rms: 0.5,
    };
    let ch = cry.feed(&mut g);
    assert!(g.is_loud(), "{ch:?}");
}
