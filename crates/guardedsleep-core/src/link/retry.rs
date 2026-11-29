//! When the next attempt may start: the backoff after a failure, the hold after a refused peer
//! and the immediate retry (ADR-017 §6).

use super::constants::{BACKOFF_MS, CAP_MS, LONG_CAP_MS, LONG_OUTAGE_MS, MISMATCH_HOLD_MS};
use super::state::Link;

impl Link {
    /// The wait before the next try after `failures` failures in a row.
    pub(super) fn delay(&self, failures: u32) -> u64 {
        match BACKOFF_MS.get(failures as usize) {
            Some(d) => *d,
            None if self.now.saturating_sub(self.outage.last_success_at) >= LONG_OUTAGE_MS => {
                LONG_CAP_MS
            }
            None => CAP_MS,
        }
    }

    /// An attempt failed: count it and wait before the next one (never before a running hold).
    pub(super) fn try_failed(&mut self) {
        let d = self.delay(self.flow.fail_count);
        self.flow.fail_count += 1;
        self.flow.next_try_at = (self.now + d).max(self.flow.hold_until);
    }

    /// Backs off after a peer was refused and holds the next attempt for at least
    /// [`MISMATCH_HOLD_MS`]: a wrong key must not be retried at full speed.
    pub(super) fn hold_after_refusal(&mut self) {
        let d = self.delay(self.flow.fail_count).max(MISMATCH_HOLD_MS);
        self.flow.fail_count += 1;
        self.flow.hold_until = self.now + d;
        self.flow.next_try_at = self.flow.hold_until;
    }

    /// Something changed for the better (the network, a new peer session): try at once, without
    /// the backoff, but not before a running hold.
    pub(super) fn immediate_retry(&mut self) {
        self.flow.fail_count = 0;
        self.flow.next_try_at = self.now.max(self.flow.hold_until);
        self.flow.outstanding = None;
    }
}
