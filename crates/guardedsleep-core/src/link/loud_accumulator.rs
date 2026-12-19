//! Loud time within a span (`rework-noise-alerting`, design D5): the breakthrough of a pause
//! counts 60 s within 2 minutes, the soft alert window will count 20 s within 60 s. The span
//! between two consecutive loud reports counts as loud when the gap is at most `STILL_LOUD_MS`;
//! a longer gap counts nothing.

use super::constants::STILL_LOUD_MS;

/// The loud stretches of the last `span_ms`, merged when they touch.
#[derive(Debug, Clone)]
pub(super) struct LoudAccumulator {
    /// Loud time that is enough.
    need_ms: u64,
    span_ms: u64,
    last_report: Option<u64>,
    /// `(start, end)` of the loud stretches, oldest first.
    stretches: Vec<(u64, u64)>,
}

impl LoudAccumulator {
    pub(super) fn new(need_ms: u64, span_ms: u64) -> LoudAccumulator {
        LoudAccumulator {
            need_ms,
            span_ms,
            last_report: None,
            stretches: Vec::new(),
        }
    }

    /// A loud report at `now`.
    pub(super) fn report(&mut self, now: u64) {
        if let Some(prev) = self
            .last_report
            .filter(|p| now.saturating_sub(*p) <= STILL_LOUD_MS)
        {
            match self.stretches.last_mut() {
                Some(last) if last.1 == prev => last.1 = now,
                _ => self.stretches.push((prev, now)),
            }
        }
        self.last_report = Some(now);
        let from = now.saturating_sub(self.span_ms);
        self.stretches.retain(|(_, end)| *end > from);
    }

    /// Loud time within the span that ends at `now`.
    pub(super) fn loud_ms(&self, now: u64) -> u64 {
        let from = now.saturating_sub(self.span_ms);
        self.stretches
            .iter()
            .map(|(start, end)| end.min(&now).saturating_sub(*start.max(&from)))
            .sum()
    }

    /// Is there enough loud time?
    pub(super) fn reached(&self, now: u64) -> bool {
        self.loud_ms(now) >= self.need_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reports(acc: &mut LoudAccumulator, from: u64, to: u64) {
        for t in (from..=to).step_by(5_000) {
            acc.report(t);
        }
    }

    #[test]
    fn consecutive_reports_add_up() {
        let mut acc = LoudAccumulator::new(60_000, 120_000);
        reports(&mut acc, 0, 55_000);
        assert!(!acc.reached(55_000));
        acc.report(60_000);
        assert!(acc.reached(60_000));
    }

    #[test]
    fn reports_at_the_longest_heartbeat_still_add_up() {
        // A baby that stays loud is reported only by its heartbeats, so even at the longest
        // interval the loud time must accumulate.
        let mut acc = LoudAccumulator::new(60_000, 120_000);
        for t in (0..=60_000).step_by(crate::link::constants::MAX_HEARTBEAT_MS as usize) {
            acc.report(t);
        }
        assert!(acc.reached(60_000), "{} ms", acc.loud_ms(60_000));
    }

    #[test]
    fn a_gap_longer_than_still_loud_counts_nothing() {
        let mut acc = LoudAccumulator::new(60_000, 120_000);
        acc.report(0);
        acc.report(13_001);
        assert_eq!(acc.loud_ms(13_001), 0);
        acc.report(26_001);
        assert_eq!(acc.loud_ms(26_001), 13_000);
    }

    #[test]
    fn a_gap_of_exactly_still_loud_counts() {
        let mut acc = LoudAccumulator::new(60_000, 120_000);
        acc.report(0);
        acc.report(13_000);
        assert_eq!(acc.loud_ms(13_000), 13_000);
    }

    #[test]
    fn bursts_within_the_span_add_up_and_old_loud_time_falls_out() {
        let mut acc = LoudAccumulator::new(60_000, 120_000);
        for from in [0, 40_000, 80_000] {
            reports(&mut acc, from, from + 20_000);
        }
        assert_eq!(acc.loud_ms(100_000), 60_000);
        assert!(acc.reached(100_000));
        // 70 s later the first burst has left the 2-minute span and the second is cut in half.
        assert_eq!(acc.loud_ms(170_000), 30_000);
        assert!(!acc.reached(170_000));
    }

    #[test]
    fn the_parameters_decide_what_is_enough() {
        let mut acc = LoudAccumulator::new(20_000, 60_000);
        reports(&mut acc, 0, 20_000);
        assert!(acc.reached(20_000));
    }

    #[test]
    fn touching_stretches_merge_into_one() {
        let mut acc = LoudAccumulator::new(60_000, 120_000);
        reports(&mut acc, 0, 20_000);
        assert_eq!(acc.stretches, vec![(0, 20_000)]);
    }

    #[test]
    fn a_stretch_that_ends_exactly_where_the_span_starts_is_dropped() {
        let mut acc = LoudAccumulator::new(60_000, 120_000);
        acc.report(0);
        acc.report(5_000);
        assert_eq!(acc.stretches, vec![(0, 5_000)]);
        // The span of this report starts at 5 s: the old stretch ends there and counts nothing.
        acc.report(125_000);
        assert!(acc.stretches.is_empty(), "{:?}", acc.stretches);
    }
}
