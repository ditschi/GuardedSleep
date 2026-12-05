//! The noisy stretch in progress: from the first loud sample to the release.

use super::RELEASE;
use crate::time::{DurationMs, MonoMs};

/// The noisy stretch in progress: when it started and when it last had a loud sample.
#[derive(Debug, Clone, Default)]
pub(super) struct Stretch {
    since: Option<MonoMs>,
    last_loud_at: Option<MonoMs>,
}

impl Stretch {
    /// No loud sample for the release time: the stretch is over.
    pub(super) fn is_expired(&self, now: MonoMs) -> bool {
        self.last_loud_at.is_none_or(|t| now.since(t) >= RELEASE)
    }

    pub(super) fn note_loud(&mut self, now: MonoMs) {
        self.last_loud_at = Some(now);
        self.since.get_or_insert(now);
    }

    /// When the stretch in progress began.
    pub(super) fn started_at(&self) -> Option<MonoMs> {
        self.since
    }

    pub(super) fn lasted(&self, now: MonoMs) -> Option<DurationMs> {
        self.since.map(|s| now.since(s))
    }

    /// The stretch is over; the last loud sample stays for the release check.
    pub(super) fn end(&mut self) {
        self.since = None;
    }

    /// A fresh start at `now` that has no stretch yet but counts `now` as the last loud sample, so
    /// a loud gate is not released at once.
    pub(super) fn restart(&mut self, now: MonoMs) {
        self.since = None;
        self.last_loud_at = Some(now);
    }
}
