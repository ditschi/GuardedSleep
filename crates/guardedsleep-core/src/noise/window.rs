//! The loud time of the last window: runs of loud samples, coalesced and bounded by time.

use std::collections::VecDeque;

use super::RUN_SPAN;
use crate::time::{DurationMs, MonoMs};

/// Loud samples that follow each other within [`RUN_SPAN`](super::RUN_SPAN), merged into one.
#[derive(Debug, Clone, Copy)]
struct Run {
    first: MonoMs,
    last: MonoMs,
    /// Time the samples cover, for the old rule's coverage.
    covered: DurationMs,
    /// Time the window rule counts: a loud sample after a quiet one counts at most one nominal
    /// sample.
    counted: DurationMs,
}

/// What one loud sample adds: the time it covers and the time the window rule counts.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cover {
    pub(super) covered: DurationMs,
    pub(super) counted: DurationMs,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Window {
    runs: VecDeque<Run>,
}

impl Window {
    pub(super) fn clear(&mut self) {
        self.runs.clear();
    }

    /// Adds a loud sample. Quiet samples add nothing.
    pub(super) fn push_loud(&mut self, at: MonoMs, cover: Cover) {
        if let Some(run) = self.runs.back_mut()
            && at.since(run.first) < RUN_SPAN
        {
            run.last = at;
            run.covered = run.covered.saturating_add(cover.covered);
            run.counted = run.counted.saturating_add(cover.counted);
            return;
        }
        self.runs.push_back(Run {
            first: at,
            last: at,
            covered: cover.covered,
            counted: cover.counted,
        });
    }

    /// Drops what is older than `horizon`: the buffer is bounded by time, not by a sample count,
    /// so any sample rate keeps the same window.
    pub(super) fn prune(&mut self, now: MonoMs, horizon: DurationMs) {
        while self
            .runs
            .front()
            .is_some_and(|r| r.last.after(horizon) <= now)
        {
            self.runs.pop_front();
        }
    }

    /// The loud time the window rule counts, over the whole window.
    pub(super) fn loud_total(&self) -> DurationMs {
        self.runs
            .iter()
            .fold(DurationMs::ZERO, |sum, r| sum.saturating_add(r.counted))
    }

    /// The loud time within the last `span` only (the old rule's view).
    pub(super) fn loud_cover(&self, now: MonoMs, span: DurationMs) -> DurationMs {
        self.runs
            .iter()
            .filter(|r| r.last.after(span) > now)
            .fold(DurationMs::ZERO, |sum, r| sum.saturating_add(r.covered))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: DurationMs = DurationMs::new(1000);

    fn cover() -> Cover {
        Cover {
            covered: DurationMs::new(100),
            counted: DurationMs::new(100),
        }
    }

    /// Two loud samples `gap` ms apart, then a prune that drops a run ending at 0 only.
    fn total_after_prune(gap: u64) -> DurationMs {
        let mut w = Window::default();
        w.push_loud(MonoMs::new(0), cover());
        w.push_loud(MonoMs::new(gap), cover());
        w.prune(MonoMs::new(1000), SECOND);
        w.loud_total()
    }

    #[test]
    fn a_sample_inside_the_run_span_joins_the_run() {
        // One run with last = 99 survives the prune with both samples.
        assert_eq!(total_after_prune(99), DurationMs::new(200));
    }

    #[test]
    fn a_sample_exactly_one_run_span_later_starts_a_new_run() {
        // Two runs: the first ends at 0 and is pruned, the second stays.
        assert_eq!(total_after_prune(100), DurationMs::new(100));
    }

    #[test]
    fn loud_cover_excludes_a_run_that_ends_exactly_a_span_ago() {
        let mut w = Window::default();
        w.push_loud(MonoMs::new(0), cover());
        assert_eq!(w.loud_cover(MonoMs::new(999), SECOND), DurationMs::new(100));
        assert_eq!(w.loud_cover(MonoMs::new(1000), SECOND), DurationMs::ZERO);
    }
}
