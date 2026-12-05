//! Loud periods from scripted RMS at 10 Hz. Times are monotonic milliseconds; `at` writes them as
//! clock times like the scenarios do. A "from .. to" run feeds a sample every 100 ms, both ends
//! included.

use guardedsleep_core::noise::{GateObserver, ObservedChange};
use guardedsleep_sound::collector::{Collector, Period};

const THRESHOLD: f64 = 0.2;
const LOUD: f64 = 0.5;
const QUIET: f64 = 0.01;
const STEP: u64 = 100;
const LEAD_IN: u64 = 2_000;
const CAP: u64 = 30_000;

fn at(h: u64, m: u64, s: u64) -> u64 {
    ((h * 60 + m) * 60 + s) * 1_000
}

/// Samples of one level from `from` to `to` inclusive; returns the periods finished, with the
/// sample time that finished them.
fn feed(c: &mut Collector, from: u64, to: u64, rms: f64) -> Vec<(u64, Period)> {
    let mut out = Vec::new();
    let mut t = from;
    while t <= to {
        if let Some(p) = c.sample(t, rms) {
            out.push((t, p));
        }
        t += STEP;
    }
    out
}

fn collector(hold_ms: u64) -> Collector {
    Collector::new(THRESHOLD, hold_ms)
}

// spec: sound-classification/crying-child-gives-a-capped-snippet
#[test]
fn crying_child_gives_a_capped_snippet() {
    let mut c = collector(5_000);
    let mut finished = feed(&mut c, at(2, 9, 0), at(2, 9, 59), QUIET);
    finished.extend(feed(&mut c, at(2, 10, 0), at(2, 10, 9), LOUD));
    finished.extend(feed(&mut c, at(2, 10, 10), at(2, 10, 10), 0.8));
    finished.extend(feed(&mut c, at(2, 10, 11), at(2, 12, 30), LOUD));
    finished.extend(feed(&mut c, at(2, 12, 31), at(2, 13, 30), QUIET));
    assert_eq!(
        finished,
        vec![(
            at(2, 10, 28),
            Period {
                start_ms: at(2, 9, 58),
                end_ms: at(2, 10, 28),
                peak_rms: 0.8,
                capped: true,
            }
        )]
    );
}

// spec: sound-classification/door-slam-stores-nothing
#[test]
fn door_slam_stores_nothing() {
    let mut c = collector(5_000);
    let mut finished = feed(&mut c, at(22, 59, 0), at(22, 59, 59), QUIET);
    finished.extend(feed(&mut c, at(23, 0, 0), at(23, 0, 0) + 500, 0.9));
    finished.extend(feed(&mut c, at(23, 0, 0) + 600, at(23, 1, 0), QUIET));
    assert_eq!(finished, vec![]);
}

// spec: sound-classification/hallway-talk-gives-a-short-snippet
#[test]
fn hallway_talk_gives_a_short_snippet() {
    let mut c = collector(5_000);
    let mut finished = feed(&mut c, at(21, 59, 0), at(21, 59, 59), QUIET);
    finished.extend(feed(&mut c, at(22, 0, 0), at(22, 0, 12), LOUD));
    finished.extend(feed(&mut c, at(22, 0, 12) + STEP, at(22, 0, 40), QUIET));
    assert_eq!(
        finished,
        vec![(
            at(22, 0, 14),
            Period {
                start_ms: at(21, 59, 58),
                end_ms: at(22, 0, 14),
                peak_rms: LOUD,
                capped: false,
            }
        )]
    );
}

// spec: sound-classification/two-loud-periods-give-two-entries
#[test]
fn two_loud_periods_give_two_entries() {
    let mut c = collector(5_000);
    let mut finished = feed(&mut c, at(2, 59, 0), at(2, 59, 59), QUIET);
    finished.extend(feed(&mut c, at(3, 0, 0), at(3, 0, 18), LOUD));
    finished.extend(feed(&mut c, at(3, 0, 18) + STEP, at(3, 0, 34), QUIET));
    finished.extend(feed(&mut c, at(3, 0, 35), at(3, 0, 50), LOUD));
    finished.extend(feed(&mut c, at(3, 0, 50) + STEP, at(3, 1, 20), QUIET));
    let periods: Vec<(u64, u64, bool)> = finished
        .iter()
        .map(|(_, p)| (p.start_ms, p.end_ms, p.capped))
        .collect();
    assert_eq!(
        periods,
        vec![
            (at(2, 59, 58), at(3, 0, 20), false),
            (at(3, 0, 33), at(3, 0, 52), false),
        ]
    );
}

// The gate can fire well after the hold (loud samples cover less than half of the window for a
// while); the snippet still starts 2 s before the stretch, not 2 s before the firing sample.
#[test]
fn snippet_starts_before_the_stretch_when_the_gate_fires_late() {
    let t0 = at(10, 0, 0);
    let script: Vec<(u64, u64, f64)> = vec![
        (t0 - 1_000, t0 - STEP, QUIET),
        (t0, t0 + 400, LOUD),
        (t0 + 500, t0 + 1_800, QUIET),
        (t0 + 1_900, t0 + 2_300, LOUD),
        (t0 + 2_400, t0 + 3_700, QUIET),
        (t0 + 3_800, t0 + 4_200, LOUD),
        (t0 + 4_300, t0 + 5_600, QUIET),
        (t0 + 5_700, t0 + 6_100, LOUD),
        (t0 + 6_200, t0 + 7_500, QUIET),
        (t0 + 7_600, t0 + 12_000, LOUD),
        (t0 + 12_100, t0 + 20_000, QUIET),
    ];
    // Precondition, from the core's own view of the gate: it turns loud long after the hold.
    let mut o = GateObserver::new(THRESHOLD, 5_000);
    let fired = script
        .iter()
        .flat_map(|&(a, b, rms)| (a..=b).step_by(STEP as usize).map(move |t| (t, rms)))
        .find_map(|(t, rms)| match o.sample(t, rms) {
            Some(ObservedChange::Loud {
                stretch_start_ms, ..
            }) => Some((t, stretch_start_ms)),
            _ => None,
        });
    let (fired_at, stretch_start) = fired.expect("the gate turns loud");
    assert_eq!(stretch_start, t0);
    assert!(fired_at > t0 + 5_000 + LEAD_IN, "fired at {fired_at}");

    let mut c = collector(5_000);
    let finished: Vec<(u64, Period)> = script
        .iter()
        .flat_map(|&(a, b, rms)| feed(&mut c, a, b, rms))
        .collect();
    assert_eq!(
        finished,
        vec![(
            t0 + 14_000,
            Period {
                start_ms: t0 - LEAD_IN,
                end_ms: t0 + 14_000,
                peak_rms: LOUD,
                capped: false,
            }
        )]
    );
}

#[test]
fn snippet_start_does_not_go_below_zero() {
    let mut c = collector(1_000);
    let finished = feed(&mut c, STEP, 1_000, QUIET)
        .into_iter()
        .chain(feed(&mut c, 1_100, 3_000, LOUD))
        .chain(feed(&mut c, 3_100, 8_000, QUIET))
        .collect::<Vec<_>>();
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].1.start_ms, 0);
}

/// A loud run whose stretch starts at `t0` and whose last loud sample is at `last_loud`.
fn run_ending_at(t0: u64, last_loud: u64) -> Vec<(u64, Period)> {
    let mut c = collector(5_000);
    let mut finished = feed(&mut c, t0 - 1_000, t0 - STEP, QUIET);
    finished.extend(feed(&mut c, t0, last_loud, LOUD));
    finished.extend(feed(&mut c, last_loud + STEP, last_loud + 60_000, QUIET));
    finished
}

#[test]
fn gate_quiet_exactly_at_the_cap_is_not_capped() {
    let t0 = at(4, 0, 0);
    let start = t0 - LEAD_IN;
    // The gate turns quiet 2 s after the last loud sample: exactly start + 30 s.
    let finished = run_ending_at(t0, start + CAP - 2_000);
    assert_eq!(
        finished,
        vec![(
            start + CAP,
            Period {
                start_ms: start,
                end_ms: start + CAP,
                peak_rms: LOUD,
                capped: false,
            }
        )]
    );
}

#[test]
fn gate_quiet_one_sample_after_the_cap_is_capped_once() {
    let t0 = at(4, 0, 0);
    let start = t0 - LEAD_IN;
    let finished = run_ending_at(t0, start + CAP - 2_000 + STEP);
    assert_eq!(
        finished,
        vec![(
            start + CAP,
            Period {
                start_ms: start,
                end_ms: start + CAP,
                peak_rms: LOUD,
                capped: true,
            }
        )]
    );
}

#[test]
fn gate_quiet_one_sample_before_the_cap_ends_there() {
    let t0 = at(4, 0, 0);
    let start = t0 - LEAD_IN;
    let finished = run_ending_at(t0, start + CAP - 2_000 - STEP);
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].1.end_ms, start + CAP - STEP);
    assert!(!finished[0].1.capped);
}

#[test]
fn after_a_cap_a_new_entry_needs_quiet_and_loud_again() {
    let t0 = at(5, 0, 0);
    let mut c = collector(5_000);
    let mut finished = feed(&mut c, t0 - 1_000, t0 - STEP, QUIET);
    // 60 s of continuous noise: one capped period, no second one while the gate stays loud.
    finished.extend(feed(&mut c, t0, t0 + 60_000, LOUD));
    assert_eq!(finished.len(), 1);
    assert!(finished[0].1.capped);
    // Quiet releases the gate; the next noisy stretch gives a fresh entry.
    finished.extend(feed(&mut c, t0 + 60_100, t0 + 70_000, QUIET));
    finished.extend(feed(&mut c, t0 + 70_100, t0 + 80_000, LOUD));
    finished.extend(feed(&mut c, t0 + 80_100, t0 + 90_000, QUIET));
    assert_eq!(finished.len(), 2);
    assert_eq!(finished[1].1.start_ms, t0 + 70_100 - LEAD_IN);
    assert!(!finished[1].1.capped);
}

#[test]
fn set_params_applies_to_the_next_samples() {
    let t0 = at(6, 0, 0);
    let mut c = collector(5_000);
    c.set_params(THRESHOLD, 1_000);
    let mut finished = feed(&mut c, t0 - 1_000, t0 - STEP, QUIET);
    finished.extend(feed(&mut c, t0, t0 + 3_000, LOUD));
    finished.extend(feed(&mut c, t0 + 3_100, t0 + 10_000, QUIET));
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].1.start_ms, t0 - LEAD_IN);
    assert_eq!(finished[0].1.end_ms, t0 + 5_000);
}

#[test]
fn samples_during_a_pause_feed_nothing_and_the_hold_restarts() {
    let t0 = at(7, 0, 0);
    let mut c = collector(5_000);
    feed(&mut c, t0 - 1_000, t0 - STEP, QUIET);
    c.pause(true, t0);
    // Loud samples while paused would have fired the gate at t0 + 5 s; they count for nothing.
    let during = feed(&mut c, t0, t0 + 9_900, LOUD);
    assert_eq!(during, vec![]);
    c.pause(false, t0 + 10_000);
    // The hold starts afresh: the first loud sample after the pause begins the stretch.
    let mut finished = feed(&mut c, t0 + 10_100, t0 + 13_000, LOUD);
    assert_eq!(finished, vec![]);
    finished.extend(feed(&mut c, t0 + 13_100, t0 + 30_000, QUIET));
    assert_eq!(
        finished.len(),
        0,
        "3 s of noise after the pause is below the hold"
    );
    // A full hold of noise after the pause gives a period starting 2 s before that stretch.
    let mut finished = feed(&mut c, t0 + 30_100, t0 + 38_000, LOUD);
    finished.extend(feed(&mut c, t0 + 38_100, t0 + 50_000, QUIET));
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].1.start_ms, t0 + 30_100 - LEAD_IN);
}

#[test]
fn a_period_open_across_a_pause_is_released_two_seconds_after_the_pause_ends() {
    let t0 = at(8, 0, 0);
    let mut c = collector(5_000);
    let mut finished = feed(&mut c, t0 - 1_000, t0 - STEP, QUIET);
    finished.extend(feed(&mut c, t0, t0 + 9_900, LOUD));
    assert_eq!(finished, vec![]);
    c.pause(true, t0 + 10_000);
    assert_eq!(feed(&mut c, t0 + 10_000, t0 + 19_900, QUIET), vec![]);
    c.pause(false, t0 + 20_000);
    // The release time runs from the end of the pause (the core's `restart_hold`).
    let finished = feed(&mut c, t0 + 20_000, t0 + 30_000, QUIET);
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].0, t0 + 22_000);
    assert_eq!(finished[0].1.start_ms, t0 - LEAD_IN);
    assert_eq!(finished[0].1.end_ms, t0 + 22_000);
}
