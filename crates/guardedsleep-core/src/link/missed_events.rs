//! The noise the baby buffers while the link is down, for the parent to read once it is back
//! (`audio-monitoring`, "Missed events").

use super::LinkAction;
use super::constants::{ALERT_LOG_CAP, MAX_AUDIO_GAP_MS};
use super::levels::round4;
use super::state::Link;
use super::verified::Recovery;
use crate::protocol::DataMessage;

impl Link {
    /// Test reader: how many noise entries the link buffers for the next missed-events report.
    #[cfg(test)]
    pub(crate) fn logged_alerts_for_test(&self) -> usize {
        self.audio.alert_log.len()
    }

    pub(super) fn log_alert(&mut self, rms: f64) {
        let now = self.now;
        if self.audio.alert_log.len() >= ALERT_LOG_CAP
            && let Some((t, _)) = self.audio.alert_log.pop_front()
        {
            self.audio.alert_log_dropped_t =
                Some(self.audio.alert_log_dropped_t.map_or(t, |d| d.max(t)));
        }
        self.audio.alert_log.push_back((now, rms));
    }

    /// Baby: the noise the baby buffered while the link was down, for the parent. A first
    /// connection says nothing unless there was noise.
    pub(super) fn send_missed_events(&mut self, recovery: &Recovery, out: &mut Vec<LinkAction>) {
        let seed = self.audio.released_seed.take();
        let start = seed.map_or_else(
            || recovery.outage_start.unwrap_or(self.started_at),
            |(since, _)| since,
        );
        let (count, max_rms) = self.alerts_since(start);
        let complete = seed.map_or_else(
            || self.outage_fully_listened(start) && !recovery.first,
            |(_, complete)| complete,
        );
        let down_ms = seed.map_or(recovery.down_ms, |(since, _)| {
            self.now.saturating_sub(since)
        });
        self.audio.outage_max_gap = 0;
        self.audio.alert_log.clear();
        self.audio.alert_log_dropped_t = None;
        if !recovery.first || count > 0 {
            self.send_app(
                &DataMessage::MissedEvents {
                    count,
                    max_rms: round4(max_rms),
                    complete,
                    down_ms,
                },
                out,
            );
        }
    }

    /// Hub: a link that was released since `since` takes the hub's events of that time into its
    /// log, for the missed-events report of its next trusted connection. Call it after the start.
    pub(crate) fn seed_missed(&mut self, since: u64, events: &[(u64, f64)], complete: bool) {
        self.audio.alert_log.extend(events.iter().copied());
        self.audio.released_seed = Some((since, complete));
    }

    /// How many alerts the log holds from `start` on, and the loudest of them.
    fn alerts_since(&self, start: u64) -> (u32, f64) {
        let mut count = 0u32;
        let mut max_rms = 0.0f64;
        for (t, rms) in &self.audio.alert_log {
            if *t >= start {
                count = count.saturating_add(1);
                max_rms = max_rms.max(*rms);
            }
        }
        (count, max_rms)
    }

    /// The log covers the whole outage that began at `start`: nothing fell out of it, and the
    /// microphone path delivered samples throughout. A silent mic path (no samples while no
    /// attempt exists) must not read as "no sounds".
    fn outage_fully_listened(&self, start: u64) -> bool {
        if self.audio.alert_log_dropped_t.is_some_and(|t| t >= start) {
            return false;
        }
        let trailing_gap = self
            .now
            .saturating_sub(self.audio.last_audio_at.unwrap_or(0).max(start));
        self.audio.outage_max_gap.max(trailing_gap) <= MAX_AUDIO_GAP_MS
    }
}
