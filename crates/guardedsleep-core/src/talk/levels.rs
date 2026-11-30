//! The room level before a talk: what the playback check compares the talk against.

use super::{
    TALK_BASELINE_MIN_SAMPLES, TALK_BASELINE_MS, TALK_BASELINE_UNSTABLE_DB, TALK_LEVEL_FLOOR,
};

pub(super) fn db(rms: f64) -> f64 {
    let x = if rms.is_finite() { rms.max(0.0) } else { 0.0 };
    20.0 * x.max(TALK_LEVEL_FLOOR).log10()
}

pub(super) fn median(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return 0.0;
    }
    let lo = sorted.get((n - 1) / 2).copied().unwrap_or(0.0);
    let hi = sorted.get(n / 2).copied().unwrap_or(lo);
    (lo + hi) / 2.0
}

/// What the check knows when the chime would start.
#[derive(Debug, Clone, Copy)]
pub struct CheckStart<'a> {
    /// The `(time, rms)` samples of the gate before now (the caller keeps them while the gate is
    /// not paused).
    pub recent: &'a [(u64, f64)],
    /// The noise threshold.
    pub threshold: f64,
    /// Whether the gate is loud.
    pub noise_event: bool,
    /// Whether the baby platform captures without echo cancellation.
    pub raw: bool,
    /// Whether a chime plays.
    pub chime: bool,
}

impl CheckStart<'_> {
    /// The room level before the talk in dB; `None` when the check cannot decide.
    pub(super) fn baseline_db(&self, now: u64) -> Option<f64> {
        let from = now.saturating_sub(TALK_BASELINE_MS);
        let mut levels: Vec<f64> = self
            .recent
            .iter()
            .filter(|(t, _)| *t >= from && *t <= now)
            .map(|(_, r)| db(*r))
            .collect();
        levels.sort_by(|a, b| a.total_cmp(b));
        let spread = match (levels.first(), levels.last()) {
            (Some(lo), Some(hi)) => hi - lo,
            _ => f64::INFINITY,
        };
        let baseline = median(&levels);
        let decidable = self.raw
            && !self.noise_event
            && levels.len() >= TALK_BASELINE_MIN_SAMPLES
            && spread <= TALK_BASELINE_UNSTABLE_DB
            && baseline < db(self.threshold);
        decidable.then_some(baseline)
    }
}
