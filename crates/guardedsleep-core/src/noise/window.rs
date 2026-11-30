//! The sliding window of the last hold time: which samples were loud and what they covered.

use std::collections::VecDeque;

use super::MAX_WINDOW_ENTRIES;
use crate::time::{DurationMs, MonoMs};

#[derive(Debug, Clone, Copy)]
pub(super) struct Entry {
    pub(super) at: MonoMs,
    pub(super) covered: DurationMs,
    pub(super) loud: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Window {
    entries: VecDeque<Entry>,
}

impl Window {
    pub(super) fn clear(&mut self) {
        self.entries.clear();
    }

    /// Adds a sample and drops what is older than `hold` (and anything beyond the buffer bound).
    pub(super) fn push(&mut self, entry: Entry, hold: DurationMs) {
        let now = entry.at;
        self.entries.push_back(entry);
        while self
            .entries
            .front()
            .is_some_and(|e| e.at.after(hold) <= now)
            || self.entries.len() > MAX_WINDOW_ENTRIES
        {
            self.entries.pop_front();
        }
    }

    /// How long the loud samples of the window cover.
    pub(super) fn loud_cover(&self) -> DurationMs {
        self.entries
            .iter()
            .filter(|e| e.loud)
            .fold(DurationMs::ZERO, |sum, e| sum.saturating_add(e.covered))
    }
}
