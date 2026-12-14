//! The loud time of the last window: runs of loud samples, coalesced and bounded by time.

use std::collections::VecDeque;

use super::RUN_SPAN;
use crate::time::{DurationMs, MonoMs};

/// Loud samples that follow each other within [`RUN_SPAN`](super::RUN_SPAN), merged into one.
#[derive(Debug, Clone, Copy)]
struct Run {
    first: MonoMs,
    last: MonoMs,
    covered: DurationMs,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Window {
    runs: VecDeque<Run>,
}

impl Window {
    pub(super) fn clear(&mut self) {
        self.runs.clear();
    }

    /// Adds a loud sample that covers `covered`. Quiet samples add nothing.
    pub(super) fn push_loud(&mut self, at: MonoMs, covered: DurationMs) {
        if let Some(run) = self.runs.back_mut()
            && at.since(run.first) < RUN_SPAN
        {
            run.last = at;
            run.covered = run.covered.saturating_add(covered);
            return;
        }
        self.runs.push_back(Run {
            first: at,
            last: at,
            covered,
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

    /// The loud time of the whole window.
    pub(super) fn loud_total(&self) -> DurationMs {
        self.runs
            .iter()
            .fold(DurationMs::ZERO, |sum, r| sum.saturating_add(r.covered))
    }

    /// The loud time within the last `span` only (the old rule's view).
    pub(super) fn loud_cover(&self, now: MonoMs, span: DurationMs) -> DurationMs {
        self.runs
            .iter()
            .filter(|r| r.last.after(span) > now)
            .fold(DurationMs::ZERO, |sum, r| sum.saturating_add(r.covered))
    }
}
