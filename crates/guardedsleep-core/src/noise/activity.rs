//! Room activity: how much of the last minute was loud, however short the single sounds
//! (`audio-monitoring` "Room activity measure"). The noise gate filters knocks and wants a held
//! stretch; this measure only adds up loud time, so a child who moves about stays visible.
//! It raises no alert and feeds no escalation.

use std::collections::VecDeque;

use super::{
    ACTIVITY_LOUD, ACTIVITY_WINDOW, MAX_ACTIVITY_ENTRIES, MAX_SAMPLE_COVER, NOMINAL_SAMPLE,
};
use crate::time::{DurationMs, MonoMs};

/// A loud sample: when it came and how much time it stands for.
#[derive(Debug, Clone, Copy)]
struct Loud {
    at: MonoMs,
    covered: DurationMs,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ActivityWindow {
    prev_at: Option<MonoMs>,
    /// Loud samples, oldest first; once older than the window they no longer count. Bounded;
    /// when full the oldest is dropped, which can only make the room look quieter.
    loud: VecDeque<Loud>,
}

impl ActivityWindow {
    /// One sample at `now`. It counts as loud when `rms` reaches the gate `threshold` as it is
    /// at this sample, and covers the time since the previous sample, at most
    /// [`MAX_SAMPLE_COVER`]. A sample that is not a number is quiet.
    pub(crate) fn sample(&mut self, now: MonoMs, rms: f64, threshold: f64) {
        let covered = self
            .prev_at
            .map_or(NOMINAL_SAMPLE, |p| now.since(p).min(MAX_SAMPLE_COVER));
        self.prev_at = Some(now);
        if rms.is_finite() && rms >= threshold {
            if self.loud.len() >= MAX_ACTIVITY_ENTRIES {
                self.loud.pop_front();
            }
            self.loud.push_back(Loud { at: now, covered });
        }
    }

    /// At least [`ACTIVITY_LOUD`] of the last [`ACTIVITY_WINDOW`] was loud. Silence needs no
    /// samples: the loud time ages out by itself.
    pub(crate) fn is_active(&self, now: MonoMs) -> bool {
        let loud = self
            .loud
            .iter()
            .filter(|e| now.since(e.at) < ACTIVITY_WINDOW)
            .fold(DurationMs::ZERO, |sum, e| sum.saturating_add(e.covered));
        loud >= ACTIVITY_LOUD
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: f64 = 0.2;

    const STEP: DurationMs = DurationMs::new(100);

    /// Samples every 100 ms from `from` to `to`, all at `rms`.
    fn feed(w: &mut ActivityWindow, from: MonoMs, to: MonoMs, rms: f64) {
        let mut t = from;
        while t <= to {
            w.sample(t, rms, T);
            t = t.after(STEP);
        }
    }

    #[test]
    fn six_seconds_of_loud_time_make_the_room_active() {
        let mut w = ActivityWindow::default();
        // 60 loud samples of 100 ms, the first one covers the nominal interval.
        feed(&mut w, MonoMs::new(0), MonoMs::new(5_900), 0.5);
        assert!(w.is_active(MonoMs::new(5_900)));
    }

    #[test]
    fn five_thousand_nine_hundred_ms_are_not_enough() {
        let mut w = ActivityWindow::default();
        feed(&mut w, MonoMs::new(0), MonoMs::new(5_800), 0.5);
        assert!(!w.is_active(MonoMs::new(5_800)));
    }

    #[test]
    fn quiet_samples_add_nothing() {
        let mut w = ActivityWindow::default();
        feed(&mut w, MonoMs::new(0), MonoMs::new(30_000), 0.01);
        assert!(!w.is_active(MonoMs::new(30_000)));
    }

    #[test]
    fn loud_time_ages_out_after_the_window() {
        let mut w = ActivityWindow::default();
        feed(&mut w, MonoMs::new(0), MonoMs::new(5_900), 0.5);
        assert!(w.is_active(MonoMs::new(59_900)));
        assert!(!w.is_active(MonoMs::new(5_900 + 60_000)));
    }

    #[test]
    fn a_sample_exactly_one_window_old_no_longer_counts() {
        let mut w = ActivityWindow::default();
        feed(&mut w, MonoMs::new(0), MonoMs::new(5_900), 0.5);
        assert!(w.is_active(MonoMs::new(59_999)));
        // The sample at 0 has aged out; 5 900 ms of loud time remain.
        assert!(!w.is_active(MonoMs::new(60_000)));
    }

    #[test]
    fn a_long_gap_counts_for_one_second_only() {
        let mut w = ActivityWindow::default();
        w.sample(MonoMs::new(0), 0.5, T);
        w.sample(MonoMs::new(10_000), 0.5, T);
        // 100 ms (first sample) + 1 000 ms (capped gap).
        feed(&mut w, MonoMs::new(10_100), MonoMs::new(14_800), 0.5);
        assert!(!w.is_active(MonoMs::new(14_800)));
        feed(&mut w, MonoMs::new(14_900), MonoMs::new(14_900), 0.5);
        assert!(w.is_active(MonoMs::new(14_900)));
    }

    #[test]
    fn the_threshold_of_each_sample_decides() {
        let mut w = ActivityWindow::default();
        for t in (0..6_000).step_by(100) {
            w.sample(MonoMs::new(t), 0.3, 0.5);
        }
        assert!(!w.is_active(MonoMs::new(6_000)));
        for t in (6_000..12_000).step_by(100) {
            w.sample(MonoMs::new(t), 0.3, 0.25);
        }
        assert!(w.is_active(MonoMs::new(12_000)));
    }

    #[test]
    fn memory_stays_bounded_for_a_fast_sampler() {
        let mut w = ActivityWindow::default();
        for t in 0..20_000 {
            w.sample(MonoMs::new(t), 0.5, T);
        }
        assert!(w.loud.len() <= MAX_ACTIVITY_ENTRIES);
    }

    #[test]
    fn a_non_number_is_quiet() {
        let mut w = ActivityWindow::default();
        feed(&mut w, MonoMs::new(0), MonoMs::new(10_000), f64::NAN);
        assert!(!w.is_active(MonoMs::new(10_000)));
    }
}
