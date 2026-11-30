//! The sliding window of the last hold time: which samples were loud and what they covered.

use std::collections::VecDeque;

use super::MAX_WINDOW_ENTRIES;

#[derive(Debug, Clone, Copy)]
pub(super) struct Entry {
    pub(super) at_ms: u64,
    pub(super) covered_ms: u64,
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

    /// Adds a sample and drops what is older than `hold_ms` (and anything beyond the buffer bound).
    pub(super) fn push(&mut self, entry: Entry, hold_ms: u64) {
        let now_ms = entry.at_ms;
        self.entries.push_back(entry);
        while self
            .entries
            .front()
            .is_some_and(|e| e.at_ms.saturating_add(hold_ms) <= now_ms)
            || self.entries.len() > MAX_WINDOW_ENTRIES
        {
            self.entries.pop_front();
        }
    }

    /// How long the loud samples of the window cover.
    pub(super) fn loud_cover_ms(&self) -> u64 {
        self.entries
            .iter()
            .filter(|e| e.loud)
            .map(|e| e.covered_ms)
            .sum()
    }
}
