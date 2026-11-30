//! The ledger of the pauses a talk causes: how much of the budget window they use and when a
//! grant fits again.

use super::{TALK_BUDGET_MS, TALK_BUDGET_WINDOW_MS, TALK_CHIME_TIMEOUT_MS};
use super::{TALK_MIN_GRANT_MS, TALK_NOISE_TAIL_MS};

/// What a pause costs besides the talk itself: the chime (at most its timeout) and the tail.
pub(super) const PAUSE_OVERHEAD_MS: u64 = TALK_CHIME_TIMEOUT_MS + TALK_NOISE_TAIL_MS;

/// A stretch of paused noise detection, in the core's monotonic milliseconds.
#[derive(Debug, Clone, Copy)]
pub(super) struct Span {
    pub(super) start: u64,
    pub(super) end: u64,
}

impl Span {
    /// The part of the span that lies inside the budget window ending at `now`.
    fn inside_window_ms(self, now: u64) -> u64 {
        let from = now.saturating_sub(TALK_BUDGET_WINDOW_MS);
        self.end.min(now).saturating_sub(self.start.max(from))
    }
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

    /// Milliseconds of noise detection paused within the window ending at `now`, `running` being
    /// the pause that has not ended yet.
    pub(super) fn used_ms(&self, now: u64, running: Option<Span>) -> u64 {
        let running = running.map_or(0, |span| span.inside_window_ms(now));
        self.done.iter().fold(running, |sum, span| {
            sum.saturating_add(span.inside_window_ms(now))
        })
    }

    /// How long until a grant of at least [`TALK_MIN_GRANT_MS`] fits again as old pauses age out
    /// of the window; `used` is what the window holds now.
    pub(super) fn retry_ms(&self, now: u64, used: u64) -> u64 {
        let from = now.saturating_sub(TALK_BUDGET_WINDOW_MS);
        let fits = TALK_BUDGET_MS - PAUSE_OVERHEAD_MS - TALK_MIN_GRANT_MS;
        let mut excess = used.saturating_sub(fits);
        for span in &self.done {
            let start = span.start.max(from);
            let len = span.end.saturating_sub(start);
            if len == 0 {
                continue;
            }
            if excess <= len {
                // The piece starting at `start` leaves the window one millisecond per millisecond
                // from `start + window` on.
                return (start + TALK_BUDGET_WINDOW_MS + excess).saturating_sub(now);
            }
            excess -= len;
        }
        TALK_BUDGET_WINDOW_MS
    }

    pub(super) fn prune(&mut self, now: u64) {
        let from = now.saturating_sub(TALK_BUDGET_WINDOW_MS);
        self.done.retain(|span| span.end > from);
    }
}
