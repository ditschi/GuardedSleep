//! The hub's alert log (`multi-parent-pairings`, `parent-adjusts-sensitivity`): one record of the
//! noise events of the run, so that a link that was released while the room got loud can hand its
//! parent the missed events once it is trusted again. Each entry is one (event, link) pair: links
//! that share an event number (equal settings) share an entry and set their bit in its mask, and
//! a link's missed list holds only the events its own gate opened.

use std::collections::VecDeque;

use crate::link::{ALERT_LOG_CAP, MAX_AUDIO_GAP_MS};
use crate::protocol::NoiseEventRef;

#[derive(Debug, Default)]
pub(super) struct AlertLog {
    /// Each event of this run, oldest first.
    events: VecDeque<Entry>,
    /// The newest time an event fell out of the capped log.
    dropped_at: Option<u64>,
    last_sample_at: Option<u64>,
    /// When a gap between microphone samples ended, newest last (never more than a few).
    gaps: VecDeque<u64>,
}

/// One event of the run: its time and level, and the links whose gate opened it.
#[derive(Debug)]
struct Entry {
    event: NoiseEventRef,
    at: u64,
    rms: f64,
    links: u32,
}

/// The bit of a link in an entry's mask (links beyond the mask never occur: at most five).
fn bit(link: u8) -> u32 {
    debug_assert!(link < 32, "a link index beyond the mask");
    1u32.checked_shl(u32::from(link)).unwrap_or(0)
}

/// What a link seeds into its own log: the events since its release and whether they are all.
pub(super) struct Missed {
    pub(super) since: u64,
    pub(super) events: Vec<(u64, f64)>,
    pub(super) complete: bool,
}

impl AlertLog {
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    /// One microphone sample arrived: notes a gap the log could not have seen events in.
    pub(super) fn sample(&mut self, now: u64) {
        if self
            .last_sample_at
            .is_some_and(|t| now.saturating_sub(t) > MAX_AUDIO_GAP_MS)
        {
            self.gaps.push_back(now);
            self.gaps.truncate(32);
        }
        self.last_sample_at = Some(now);
    }

    /// `link`'s gate opened `event` at `entry` (time and level): logged once per (event, link).
    /// Links share an entry only when event number and time are equal; gates with other
    /// thresholds number their first event alike but open it at another time.
    pub(super) fn note(
        &mut self,
        link: u8,
        event: Option<NoiseEventRef>,
        entry: Option<(u64, f64)>,
    ) {
        let (Some(event), Some((at, rms))) = (event, entry) else {
            return;
        };
        let mask = bit(link);
        if let Some(known) = self
            .events
            .iter_mut()
            .rev()
            .find(|e| e.event == event && e.at == at)
        {
            known.links |= mask;
            return;
        }
        if self.events.len() >= ALERT_LOG_CAP
            && let Some(old) = self.events.pop_front()
        {
            self.dropped_at = Some(self.dropped_at.map_or(old.at, |d| d.max(old.at)));
        }
        self.events.push_back(Entry {
            event,
            at,
            rms,
            links: mask,
        });
    }

    /// The events of `link` from `since` on, complete when none fell out of the log and the microphone
    /// path delivered samples throughout.
    pub(super) fn since(&self, link: u8, since: u64, now: u64) -> Missed {
        let trailing = now.saturating_sub(self.last_sample_at.unwrap_or(0).max(since));
        let complete = self.dropped_at.is_none_or(|t| t < since)
            && self.gaps.iter().all(|t| *t < since)
            && trailing <= MAX_AUDIO_GAP_MS;
        Missed {
            since,
            events: self
                .events
                .iter()
                .filter(|e| e.at >= since && e.links & bit(link) != 0)
                .map(|e| (e.at, e.rms))
                .collect(),
            complete,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(seq: u32) -> Option<NoiseEventRef> {
        Some(NoiseEventRef { nonce: 9, seq })
    }

    // spec: link-supervision/missed-events-after-rejoin
    #[test]
    fn an_event_is_logged_once_per_link_however_often_it_is_reported() {
        let mut log = AlertLog::default();
        log.sample(1_000);
        log.note(0, id(1), Some((1_000, 0.6)));
        log.note(0, id(1), Some((1_000, 0.6)));
        log.note(1, id(1), Some((1_000, 0.6)));
        log.note(0, id(2), Some((1_500, 0.7)));
        assert_eq!(
            log.since(0, 0, 1_600).events,
            vec![(1_000, 0.6), (1_500, 0.7)]
        );
        assert_eq!(log.since(1, 0, 1_600).events, vec![(1_000, 0.6)]);
    }

    // spec: audio-monitoring/missed-events-log-per-link
    #[test]
    fn two_links_with_the_same_number_at_different_times_keep_their_own_time_and_level() {
        let opened = [(0, 1_000, 0.6), (1, 2_000, 0.9)];
        let mut log = AlertLog::default();
        for (link, at, rms) in opened {
            log.sample(at);
            log.note(link, id(1), Some((at, rms)));
        }
        for (link, at, rms) in opened {
            assert_eq!(log.since(link, 0, 2_100).events, vec![(at, rms)]);
        }
    }

    // spec: audio-monitoring/missed-events-log-per-link
    #[test]
    fn events_with_different_numbers_per_link_are_not_double_counted() {
        let mut log = AlertLog::default();
        log.sample(1_000);
        log.note(0, id(1), Some((1_000, 0.6)));
        log.note(1, id(5), Some((1_000, 0.6)));
        assert_eq!(log.since(0, 0, 1_100).events.len(), 1);
        assert_eq!(log.since(1, 0, 1_100).events.len(), 1);
    }

    // spec: link-supervision/missed-events-after-rejoin
    #[test]
    fn a_released_link_gets_only_the_events_since_its_release_and_nothing_that_rings() {
        let mut log = AlertLog::default();
        log.sample(1_000);
        log.note(0, id(1), Some((1_000, 0.6)));
        log.sample(2_000);
        log.note(0, id(2), Some((2_000, 0.8)));
        let missed = log.since(0, 1_500, 2_500);
        // Plain data for the missed-events report: no noise alert is built from it.
        assert_eq!(missed.since, 1_500);
        assert_eq!(missed.events, vec![(2_000, 0.8)]);
        assert!(missed.complete);
    }

    // spec: link-supervision/missed-events-after-rejoin
    #[test]
    fn a_gap_in_the_microphone_samples_makes_the_list_incomplete() {
        let mut log = AlertLog::default();
        log.sample(1_000);
        log.sample(10_000);
        assert!(!log.since(0, 5_000, 10_500).complete);
        assert!(log.since(0, 10_100, 10_500).complete);
    }

    #[test]
    fn a_start_clears_the_log() {
        let mut log = AlertLog::default();
        log.note(0, id(1), Some((1_000, 0.6)));
        log.clear();
        assert!(log.since(0, 0, 2_000).events.is_empty());
    }
}
