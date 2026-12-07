//! The hub's alert log (`multi-parent-pairings`, "Shared noise gate and event ids"): one record
//! of the noise events of the run, kept for every parent link, so that a link that was released
//! while the room got loud can hand its parent the missed events once it is trusted again.
//! Events are counted once per hub, whatever the number of links.

use std::collections::VecDeque;

use crate::link::{ALERT_LOG_CAP, MAX_AUDIO_GAP_MS};
use crate::protocol::NoiseEventRef;

#[derive(Debug, Default)]
pub(super) struct AlertLog {
    /// Time and level of each event of this run, oldest first.
    events: VecDeque<(u64, f64)>,
    /// The newest time an event fell out of the capped log.
    dropped_at: Option<u64>,
    /// The last event already logged (a start of the run clears it).
    last_event: Option<NoiseEventRef>,
    last_sample_at: Option<u64>,
    /// When a gap between microphone samples ended, newest last (never more than a few).
    gaps: VecDeque<u64>,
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

    /// The current event of the links and the level of its alert: logged once per event.
    pub(super) fn note(&mut self, event: Option<NoiseEventRef>, alert: Option<(u64, f64)>) {
        let (Some(event), Some(entry)) = (event, alert) else {
            return;
        };
        if self.last_event == Some(event) {
            return;
        }
        self.last_event = Some(event);
        if self.events.len() >= ALERT_LOG_CAP
            && let Some((t, _)) = self.events.pop_front()
        {
            self.dropped_at = Some(self.dropped_at.map_or(t, |d| d.max(t)));
        }
        self.events.push_back(entry);
    }

    /// The events from `since` on, complete when none fell out of the log and the microphone
    /// path delivered samples throughout.
    pub(super) fn since(&self, since: u64, now: u64) -> Missed {
        let trailing = now.saturating_sub(self.last_sample_at.unwrap_or(0).max(since));
        let complete = self.dropped_at.is_none_or(|t| t < since)
            && self.gaps.iter().all(|t| *t < since)
            && trailing <= MAX_AUDIO_GAP_MS;
        Missed {
            since,
            events: self
                .events
                .iter()
                .filter(|(t, _)| *t >= since)
                .copied()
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
    fn an_event_is_logged_once_however_many_links_report_it() {
        let mut log = AlertLog::default();
        log.sample(1_000);
        log.note(id(1), Some((1_000, 0.6)));
        log.note(id(1), Some((1_000, 0.6)));
        log.note(id(2), Some((1_500, 0.7)));
        let missed = log.since(0, 1_600);
        assert_eq!(missed.events, vec![(1_000, 0.6), (1_500, 0.7)]);
    }

    // spec: link-supervision/missed-events-after-rejoin
    #[test]
    fn a_released_link_gets_only_the_events_since_its_release_and_nothing_that_rings() {
        let mut log = AlertLog::default();
        log.sample(1_000);
        log.note(id(1), Some((1_000, 0.6)));
        log.sample(2_000);
        log.note(id(2), Some((2_000, 0.8)));
        let missed = log.since(1_500, 2_500);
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
        assert!(!log.since(5_000, 10_500).complete);
        assert!(log.since(10_100, 10_500).complete);
    }

    #[test]
    fn a_start_clears_the_log() {
        let mut log = AlertLog::default();
        log.note(id(1), Some((1_000, 0.6)));
        log.clear();
        assert!(log.since(0, 2_000).events.is_empty());
    }
}
