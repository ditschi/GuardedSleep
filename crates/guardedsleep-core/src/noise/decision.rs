//! What one sample means for the gate: how long it counts and whether it turns the gate loud or
//! quiet.

use super::gate::{GateChange, NoiseGate};
use super::{MAX_SAMPLE_COVER_MS, NOMINAL_SAMPLE_MS};

impl NoiseGate {
    /// How long this sample counts for: the time since the previous one, at most the cap.
    pub(super) fn cover_of(&self, now_ms: u64) -> u64 {
        self.prev_at.map_or(NOMINAL_SAMPLE_MS, |p| {
            now_ms.saturating_sub(p).min(MAX_SAMPLE_COVER_MS)
        })
    }

    pub(super) fn on_loud_sample(&mut self, now_ms: u64, rms: f64) -> Option<GateChange> {
        if self.loud || !self.has_held(now_ms) {
            return None;
        }
        self.loud = true;
        Some(GateChange::Loud { rms })
    }

    /// The stretch lasted at least the hold time and its loud samples cover at least half of it.
    fn has_held(&self, now_ms: u64) -> bool {
        let lasted = self
            .stretch
            .lasted_ms(now_ms)
            .is_some_and(|ms| ms >= self.hold_ms);
        let half_covered = self.window.loud_cover_ms().saturating_mul(2) >= self.hold_ms;
        lasted && half_covered
    }

    /// A quiet sample releases a loud gate once the stretch expired.
    pub(super) fn on_quiet_sample(&mut self, expired: bool) -> Option<GateChange> {
        if !(self.loud && expired) {
            return None;
        }
        self.loud = false;
        Some(GateChange::Quiet)
    }
}
