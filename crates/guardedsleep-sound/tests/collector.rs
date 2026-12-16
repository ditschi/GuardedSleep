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

/// One run of equal samples, `from` to `to` inclusive.
#[derive(Clone, Copy)]
struct Seg {
    from: u64,
    to: u64,
    rms: f64,
}

const fn seg(from: u64, to: u64, rms: f64) -> Seg {
    Seg { from, to, rms }
}

/// Plays the runs in order through `c`; the periods finished, with the time that finished them.
fn play(c: &mut Collector, script: &[Seg]) -> Vec<(u64, Period)> {
    script
        .iter()
        .flat_map(|g| feed(c, g.from, g.to, g.rms))
        .collect()
}

/// `play` on a fresh collector with a 5 s hold.
fn run_script(script: &[Seg]) -> Vec<(u64, Period)> {
    play(&mut collector(5_000), script)
}

/// One second of quiet that ends just before `t0`.
fn quiet_before(t0: u64) -> Seg {
    seg(t0 - 1_000, t0 - STEP, QUIET)
}

fn period(start_ms: u64, end_ms: u64, peak_rms: f64, index: u32) -> Period {
    Period {
        start_ms,
        end_ms,
        peak_rms,
        index,
    }
}

/// The script gives exactly one period, finished at `at_ms`.
fn assert_one_period(script: &[Seg], at_ms: u64, expected: Period) {
    assert_eq!(run_script(script), vec![(at_ms, expected)]);
}

// spec: sound-classification/long-crying-gives-consecutive-segments
#[test]
fn long_crying_gives_consecutive_segments() {
    let script = [
        seg(at(2, 9, 0), at(2, 9, 59), QUIET),
        seg(at(2, 10, 0), at(2, 10, 9), LOUD),
        seg(at(2, 10, 10), at(2, 10, 10), 0.8),
        seg(at(2, 10, 11), at(2, 12, 30), LOUD),
        seg(at(2, 12, 31), at(2, 13, 30), QUIET),
    ];
    let finished = run_script(&script);
    let spans: Vec<(u64, u64)> = finished
        .iter()
        .map(|(_, p)| (p.start_ms, p.end_ms))
        .collect();
    assert_eq!(spans.len(), 6, "six segments: {spans:?}");
    // Index 0 starts 2 s before the stretch; the next four are contiguous 30 s cuts (index 1..4).
    assert_eq!(
        spans[..5],
        [
            (at(2, 9, 58), at(2, 10, 28)),
            (at(2, 10, 28), at(2, 10, 58)),
            (at(2, 10, 58), at(2, 11, 28)),
            (at(2, 11, 28), at(2, 11, 58)),
            (at(2, 11, 58), at(2, 12, 28)),
        ]
    );
    // Index 5 starts at 02:12:28 (no lead-in) and ends where the gate turns quiet, after the cry.
    let (last_start, last_end) = spans[5];
    assert_eq!(last_start, at(2, 12, 28));
    assert!(
        (at(2, 12, 30)..=at(2, 12, 45)).contains(&last_end),
        "ends at the quiet edge: {last_end}"
    );
    // No gap and no overlap between any two neighbours.
    for pair in spans.windows(2) {
        assert_eq!(pair[0].1, pair[1].0, "contiguous: {spans:?}");
    }
    // Each segment is emitted when it ends.
    for ((emitted, _), (_, end)) in finished.iter().zip(&spans) {
        assert_eq!(emitted, end);
    }
    // Indexes count the segments of the period; only index 0 has the lead-in.
    let indexes: Vec<u32> = finished.iter().map(|(_, p)| p.index).collect();
    assert_eq!(indexes, vec![0, 1, 2, 3, 4, 5]);
    // The peak of the first segment includes the loud sample at 02:10:10.
    assert!((finished[0].1.peak_rms - 0.8).abs() < 1e-12);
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
    let script = [
        seg(at(21, 59, 0), at(21, 59, 59), QUIET),
        seg(at(22, 0, 0), at(22, 0, 12), LOUD),
        seg(at(22, 0, 12) + STEP, at(22, 0, 40), QUIET),
    ];
    let expected = period(at(21, 59, 58), at(22, 0, 14), LOUD, 0);
    assert_one_period(&script, at(22, 0, 14), expected);
}

// spec: sound-classification/two-loud-periods-give-two-entries
#[test]
fn two_loud_periods_give_two_entries() {
    let finished = run_script(&[
        seg(at(2, 59, 0), at(2, 59, 59), QUIET),
        seg(at(3, 0, 0), at(3, 0, 18), LOUD),
        seg(at(3, 0, 18) + STEP, at(3, 0, 34), QUIET),
        seg(at(3, 0, 35), at(3, 0, 50), LOUD),
        seg(at(3, 0, 50) + STEP, at(3, 1, 20), QUIET),
    ]);
    let periods: Vec<(u64, u64, u32)> = finished
        .iter()
        .map(|(_, p)| (p.start_ms, p.end_ms, p.index))
        .collect();
    assert_eq!(
        periods,
        vec![
            (at(2, 59, 58), at(3, 0, 20), 0),
            (at(3, 0, 33), at(3, 0, 52), 0),
        ]
    );
}

// The gate can fire well after the hold (loud samples cover less than half of the window for a
// while); the snippet still starts 2 s before the stretch, not 2 s before the firing sample.
#[test]
fn snippet_starts_before_the_stretch_when_the_gate_fires_late() {
    let t0 = at(10, 0, 0);
    let script = [
        seg(t0 - 1_000, t0 - STEP, QUIET),
        seg(t0, t0 + 400, LOUD),
        seg(t0 + 500, t0 + 1_800, QUIET),
        seg(t0 + 1_900, t0 + 2_300, LOUD),
        seg(t0 + 2_400, t0 + 3_700, QUIET),
        seg(t0 + 3_800, t0 + 4_200, LOUD),
        seg(t0 + 4_300, t0 + 5_600, QUIET),
        seg(t0 + 5_700, t0 + 6_100, LOUD),
        seg(t0 + 6_200, t0 + 7_500, QUIET),
        seg(t0 + 7_600, t0 + 12_000, LOUD),
        seg(t0 + 12_100, t0 + 20_000, QUIET),
    ];
    // Precondition, from the core's own view of the gate: it turns loud long after the hold.
    let mut o = GateObserver::new(THRESHOLD, 5_000);
    let fired = script
        .iter()
        .flat_map(|g| {
            (g.from..=g.to)
                .step_by(STEP as usize)
                .map(move |t| (t, g.rms))
        })
        .find_map(|(t, rms)| match o.sample(t, rms) {
            Some(ObservedChange::Loud {
                stretch_start_ms, ..
            }) => Some((t, stretch_start_ms)),
            _ => None,
        });
    let (fired_at, stretch_start) = fired.expect("the gate turns loud");
    assert_eq!(stretch_start, t0);
    assert!(fired_at > t0 + 5_000 + LEAD_IN, "fired at {fired_at}");

    assert_eq!(
        run_script(&script),
        vec![(t0 + 14_000, period(t0 - LEAD_IN, t0 + 14_000, LOUD, 0))]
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
    run_script(&[
        quiet_before(t0),
        seg(t0, last_loud, LOUD),
        seg(last_loud + STEP, last_loud + 60_000, QUIET),
    ])
}

#[test]
fn gate_quiet_exactly_at_the_cap_ends_the_first_segment() {
    let t0 = at(4, 0, 0);
    let start = t0 - LEAD_IN;
    // The gate turns quiet 2 s after the last loud sample: exactly start + 30 s.
    let finished = run_ending_at(t0, start + CAP - 2_000);
    assert_eq!(
        finished,
        vec![(start + CAP, period(start, start + CAP, LOUD, 0))]
    );
}

#[test]
fn gate_quiet_one_sample_after_the_cap_gives_a_one_sample_follow_on_segment() {
    let t0 = at(4, 0, 0);
    let start = t0 - LEAD_IN;
    let finished = run_ending_at(t0, start + CAP - 2_000 + STEP);
    let spans: Vec<(u64, u64)> = finished
        .iter()
        .map(|(_, p)| (p.start_ms, p.end_ms))
        .collect();
    assert_eq!(
        spans,
        vec![(start, start + CAP), (start + CAP, start + CAP + STEP)]
    );
}

#[test]
fn gate_quiet_one_sample_before_the_cap_ends_there() {
    let t0 = at(4, 0, 0);
    let start = t0 - LEAD_IN;
    let finished = run_ending_at(t0, start + CAP - 2_000 - STEP);
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].1.end_ms, start + CAP - STEP);
    assert_eq!(finished[0].1.index, 0);
}

#[test]
fn a_loud_run_past_two_caps_gives_a_segment_per_cap_and_a_fresh_entry_after_quiet() {
    let t0 = at(5, 0, 0);
    let start = t0 - LEAD_IN;
    // 60 s of continuous noise: the segment at 30 s, the next at 60 s, the third still open.
    let first = run_script(&[quiet_before(t0), seg(t0, t0 + 60_000, LOUD)]);
    let ends: Vec<u64> = first.iter().map(|(_, p)| p.end_ms).collect();
    assert_eq!(ends, vec![start + CAP, start + 2 * CAP]);
    // Quiet ends the last segment; the next noisy stretch gives a fresh period with a lead-in.
    let finished = run_script(&[
        quiet_before(t0),
        seg(t0, t0 + 60_000, LOUD),
        seg(t0 + 60_100, t0 + 70_000, QUIET),
        seg(t0 + 70_100, t0 + 80_000, LOUD),
        seg(t0 + 80_100, t0 + 90_000, QUIET),
    ]);
    assert_eq!(finished.len(), 4);
    assert_eq!(finished[2].1.start_ms, start + 2 * CAP);
    assert_eq!(finished[3].1.start_ms, t0 + 70_100 - LEAD_IN);
}

#[test]
fn set_params_applies_to_the_next_samples() {
    let t0 = at(6, 0, 0);
    let mut c = collector(5_000);
    c.set_params(THRESHOLD, 1_000);
    let finished = play(
        &mut c,
        &[
            quiet_before(t0),
            seg(t0, t0 + 3_000, LOUD),
            seg(t0 + 3_100, t0 + 10_000, QUIET),
        ],
    );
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
    let before = play(&mut c, &[quiet_before(t0), seg(t0, t0 + 9_900, LOUD)]);
    assert_eq!(before, vec![]);
    c.pause(true, t0 + 10_000);
    assert_eq!(feed(&mut c, t0 + 10_000, t0 + 19_900, QUIET), vec![]);
    c.pause(false, t0 + 20_000);
    // The release time runs from the end of the pause (the core's `restart_hold`).
    let finished = feed(&mut c, t0 + 20_000, t0 + 30_000, QUIET);
    assert_eq!(
        finished,
        vec![(t0 + 22_000, period(t0 - LEAD_IN, t0 + 22_000, LOUD, 0))]
    );
}

/// Continues a loud stretch to 11 s, then feeds quiet until the gate releases; the one period.
fn finish_after(c: &mut Collector, loud_from: u64) -> Period {
    assert!(feed(c, loud_from, 11_000, LOUD).is_empty());
    let done = feed(c, 11_100, 15_000, QUIET);
    assert_eq!(done.len(), 1, "exactly one period: {done:?}");
    done[0].1
}

#[test]
fn unpausing_a_collector_that_was_not_paused_keeps_the_hold() {
    let mut c = collector(500);
    assert!(feed(&mut c, 10_000, 10_300, LOUD).is_empty());
    c.pause(false, 10_450);
    // The stretch began at 10 s and fires at 10.5 s (the loud time before it is below the hold time); the lead-in is 2 s.
    assert_eq!(finish_after(&mut c, 10_500).start_ms, 8_000);
}

#[test]
fn the_end_of_a_pause_restarts_the_hold() {
    let mut c = collector(500);
    assert!(feed(&mut c, 10_000, 10_300, LOUD).is_empty());
    c.pause(true, 10_450);
    assert_eq!(c.sample(10_460, 0.9), None, "paused: fed nothing");
    c.pause(false, 10_470);
    let p = finish_after(&mut c, 10_500);
    // The stretch starts over with the first loud sample after the pause (10.5 s).
    assert_eq!(p.start_ms, 8_500);
    assert!(
        p.peak_rms < 0.9,
        "the sample during the pause is not counted"
    );
}

#[test]
fn peak_ignores_samples_older_than_the_keep_window() {
    // Loud for over two minutes before the gate fires (hold 125 s). One sample per second keeps
    // the core's bounded window long enough to cover the hold.
    let mut c = collector(125_000);
    let mut done = Vec::new();
    for t in (10_000..=135_000u64).step_by(1_000) {
        let rms = match t {
            10_000 => 0.9,
            // Exactly 120 s before the firing sample at 135 s: still counted.
            15_000 => 0.7,
            _ => 0.3,
        };
        done.extend(c.sample(t, rms).map(|p| (t, p)));
    }
    let [(at, p)] = done[..] else {
        panic!("one segment expected: {done:?}")
    };
    assert_eq!(at, 135_000);
    assert_eq!(p.start_ms, 8_000);
    // The 0.9 sample from 10 s is older than 120 s and gone; the 0.7 at the boundary stays.
    assert!((p.peak_rms - 0.7).abs() < 1e-12, "peak {}", p.peak_rms);
}

#[test]
fn peak_includes_recent_samples_before_the_gate_fires() {
    let mut c = collector(5_000);
    let mut done = Vec::new();
    for t in (10_000..=20_000u64).step_by(100) {
        let rms = if t == 12_000 { 0.8 } else { 0.3 };
        done.extend(c.sample(t, rms).map(|p| (t, p)));
    }
    done.extend(feed(&mut c, 20_100, 24_000, QUIET));
    let [(_, p)] = done[..] else {
        panic!("one period expected: {done:?}")
    };
    assert!((p.peak_rms - 0.8).abs() < 1e-12, "peak {}", p.peak_rms);
}

#[test]
fn a_long_loud_stretch_is_cut_exactly_at_the_cap() {
    let mut c = collector(500);
    let done = feed(&mut c, 10_000, 60_000, LOUD);
    let [(at, p)] = done[..] else {
        panic!("one cut at the cap, the next segment still open: {done:?}")
    };
    // The gate fires at 10.5 s; the snippet starts 2 s before the stretch (8 s), ends 30 s later.
    assert_eq!((p.start_ms, p.end_ms, p.index), (8_000, 8_000 + CAP, 0));
    assert_eq!(at, 8_000 + CAP, "emitted at the cap, not before or after");
}

/// Hold 125 s: with 0.3 samples every second the gate fires at 135 s, when the segments up to
/// 128 s are all due. Loud until `loud_to`, quiet after; the segments with the sample time.
fn late_fire_run(loud_to: u64, until: u64) -> Vec<(u64, u64, u64, u32)> {
    let mut c = collector(125_000);
    (10_000..=until)
        .step_by(1_000)
        .filter_map(|t| {
            let rms = if t <= loud_to { 0.3 } else { 0.0 };
            c.sample(t, rms).map(|p| (t, p.start_ms, p.end_ms, p.index))
        })
        .collect()
}

#[test]
fn a_late_firing_gate_delivers_the_due_segments_one_per_sample() {
    assert_eq!(
        late_fire_run(140_000, 140_000),
        vec![
            (135_000, 8_000, 38_000, 0),
            (136_000, 38_000, 68_000, 1),
            (137_000, 68_000, 98_000, 2),
            (138_000, 98_000, 128_000, 3),
        ]
    );
}

#[test]
fn a_gate_that_turns_quiet_while_segments_are_due_still_cuts_at_the_cap() {
    // Quiet from 136 s: the gate turns quiet 2 s later, while the cuts are still being delivered.
    let done = late_fire_run(135_000, 150_000);
    let longest = done.iter().map(|&(_, s, e, _)| e - s).max();
    assert_eq!(
        longest,
        Some(CAP),
        "no segment is longer than the cap: {done:?}"
    );
    assert!(
        done.windows(2).all(|w| w[0].2 == w[1].1),
        "contiguous: {done:?}"
    );
    assert_eq!(done.last().map(|&(_, _, _, i)| i), Some(4), "{done:?}");
}
