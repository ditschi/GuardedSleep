//! The daily count of active pairings (change `count-active-pairings`, design D1, D2 and D5).
//! A room id is held only while the platform counts, only until the day ends, and leaves this
//! module as a number.

use std::collections::HashSet;
use std::fmt;

use super::{Entropy, Relay};

/// The most ids one day may hold; further pairings are left out and the day is marked.
pub(super) const DAILY_ID_LIMIT: usize = 100_000;

/// A UTC day as the platform counts it: Unix seconds / 86400.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtcDay(pub u64);

/// What is left of an ended day: no id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayTotal {
    pub day: UtcDay,
    pub count: usize,
    /// The day was not counted in full.
    pub incomplete: bool,
}

/// The count of the running day. Off until the platform tells the day.
#[derive(Debug)]
pub(super) struct DailyCount {
    running: Option<Running>,
    limit: usize,
}

#[derive(Debug)]
struct Running {
    day: UtcDay,
    ids: CountedIds,
    incomplete: bool,
}

/// Room ids are derived from a pairing, so `Debug` shows only how many there are.
#[derive(Default)]
struct CountedIds(HashSet<String>);

impl fmt::Debug for CountedIds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CountedIds({})", self.0.len())
    }
}

impl Default for DailyCount {
    fn default() -> Self {
        Self {
            running: None,
            limit: DAILY_ID_LIMIT,
        }
    }
}

impl DailyCount {
    /// Counts the pairing of a complete room once; nothing is held while counting is off.
    pub(super) fn record(&mut self, room_id: &str) {
        let Some(running) = self.running.as_mut() else {
            return;
        };
        if running.ids.0.contains(room_id) {
            return;
        }
        if running.ids.0.len() >= self.limit {
            running.incomplete = true;
            return;
        }
        running.ids.0.insert(room_id.to_owned());
    }

    fn roll(&mut self, day: UtcDay) -> Option<DayTotal> {
        if self.running.as_ref().is_some_and(|r| r.day == day) {
            return None;
        }
        // Only the direct successor of a counted day is known to start at its beginning.
        let complete = self
            .running
            .as_ref()
            .is_some_and(|r| r.day.0.checked_add(1) == Some(day.0));
        let ended = self.running.replace(Running {
            day,
            ids: CountedIds::default(),
            incomplete: !complete,
        })?;
        Some(DayTotal {
            day: ended.day,
            count: ended.ids.0.len(),
            incomplete: ended.incomplete,
        })
    }
}

impl<E: Entropy> Relay<E> {
    /// Tells the relay which day it is; the first call turns counting on. Returns the total of
    /// the day that ended with this call.
    pub fn roll_day(&mut self, day: UtcDay) -> Option<DayTotal> {
        self.daily.roll(day)
    }

    /// Ids held for the count of the running day.
    #[cfg(test)]
    pub(super) fn counted_ids(&self) -> usize {
        self.daily.running.as_ref().map_or(0, |r| r.ids.0.len())
    }

    /// Lowers [`DAILY_ID_LIMIT`], so a test reaches it with a few rooms.
    #[cfg(test)]
    pub(super) fn set_daily_id_limit(&mut self, limit: usize) {
        self.daily.limit = limit;
    }
}
