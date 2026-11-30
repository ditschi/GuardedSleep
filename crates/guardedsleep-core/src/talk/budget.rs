//! The ledger of the pauses a talk causes: how much of the budget window they use and when a
//! grant fits again.

use super::{TALK_BUDGET_MS, TALK_BUDGET_WINDOW_MS, TALK_CHIME_TIMEOUT_MS};
use super::{TALK_MIN_GRANT_MS, TALK_NOISE_TAIL_MS};
use crate::time::{DurationMs, MonoMs};

const TALK_BUDGET_WINDOW: DurationMs = DurationMs::new(TALK_BUDGET_WINDOW_MS);

/// What a pause costs besides the talk itself: the chime (at most its timeout) and the tail.
pub(super) const PAUSE_OVERHEAD: DurationMs =
    DurationMs::new(TALK_CHIME_TIMEOUT_MS + TALK_NOISE_TAIL_MS);

/// How much of the budget stays free when the window still takes a grant of the minimum size.
const FITS: DurationMs = DurationMs::new(
    TALK_BUDGET_MS - TALK_CHIME_TIMEOUT_MS - TALK_NOISE_TAIL_MS - TALK_MIN_GRANT_MS,
);

/// A stretch of paused noise detection.
#[derive(Debug, Clone, Copy)]
pub(super) struct Span {
    pub(super) start: MonoMs,
    pub(super) end: MonoMs,
}

impl Span {
    /// The part of the span that lies inside the budget window ending at `now`.
    fn inside_window(self, now: MonoMs) -> DurationMs {
        let from = window_start(now);
        self.end.min(now).since(self.start.max(from))
    }
}

/// Where the budget window that ends at `now` begins.
fn window_start(now: MonoMs) -> MonoMs {
    now.checked_before(TALK_BUDGET_WINDOW)
        .unwrap_or(MonoMs::new(0))
}

/// Finished pauses of the last budget window, oldest first.
#[derive(Debug, Clone, Default)]
pub(super) struct Budget {
    pub(super) done: Vec<Span>,
}

impl Budget {
    pub(super) fn record(&mut self, span: Span) {
        self.done.push(span);
    }

    /// Noise detection paused within the window ending at `now`, `running` being the pause that
    /// has not ended yet.
    pub(super) fn used(&self, now: MonoMs, running: Option<Span>) -> DurationMs {
        let running = running.map_or(DurationMs::ZERO, |span| span.inside_window(now));
        self.done.iter().fold(running, |sum, span| {
            sum.saturating_add(span.inside_window(now))
        })
    }

    /// How long until a grant of at least [`TALK_MIN_GRANT_MS`] fits again as old pauses age out
    /// of the window; `used` is what the window holds now.
    pub(super) fn retry(&self, now: MonoMs, used: DurationMs) -> DurationMs {
        let from = window_start(now);
        let mut excess = used.saturating_sub(FITS);
        for span in &self.done {
            let start = span.start.max(from);
            let len = span.end.since(start);
            if len == DurationMs::ZERO {
                continue;
            }
            if excess <= len {
                // The piece starting at `start` leaves the window one millisecond per millisecond
                // from `start + window` on.
                return start.after(TALK_BUDGET_WINDOW).after(excess).since(now);
            }
            excess = excess.saturating_sub(len);
        }
        TALK_BUDGET_WINDOW
    }

    pub(super) fn prune(&mut self, now: MonoMs) {
        let from = window_start(now);
        self.done.retain(|span| span.end > from);
    }
}
