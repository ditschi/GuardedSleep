//! Where an attempt is in its life: verified, finished, alive.

use super::{Attempt, AttemptEvent};
use crate::time::MonoMs;

impl Attempt {
    /// True once the proof was verified, also after the attempt finished later.
    pub fn is_verified(&self) -> bool {
        self.life.verified
    }

    /// Test support: the attempt counts as verified with its data channel open, as after a
    /// matching proof.
    #[cfg(test)]
    pub(crate) fn mark_verified_for_test(&mut self) {
        self.life.verified = true;
        self.life.dc_open = true;
    }

    /// Test support: the peer was heard at `now`, so the next tick finds the attempt alive.
    #[cfg(test)]
    pub(crate) fn mark_alive_for_test(&mut self, now: crate::time::MonoMs) {
        self.life.last_alive = now;
    }

    pub fn is_finished(&self) -> bool {
        self.life.finished
    }

    /// Time of the last DataChannel message from the peer (or of verification).
    pub fn last_alive(&self) -> MonoMs {
        self.life.last_alive
    }

    /// Verified or finished: nothing is left to negotiate.
    pub(super) fn is_settled(&self) -> bool {
        self.life.verified || self.life.finished
    }

    /// Ends the attempt with a diagnostic reason, once.
    pub(super) fn fail(&mut self, reason: &str, out: &mut Vec<AttemptEvent>) {
        if self.life.finished {
            return;
        }
        self.life.finished = true;
        out.push(AttemptEvent::Failed(reason.to_owned()));
    }
}
