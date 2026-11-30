//! Where an attempt is in its life: verified, finished, alive.

use super::{Attempt, AttemptEvent};

impl Attempt {
    /// True once the proof was verified, also after the attempt finished later.
    pub fn is_verified(&self) -> bool {
        self.life.verified
    }

    pub fn created_at(&self) -> u64 {
        self.life.created_at
    }

    pub fn is_finished(&self) -> bool {
        self.life.finished
    }

    /// Time of the last DataChannel message from the peer (or of verification).
    pub fn last_alive(&self) -> u64 {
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
