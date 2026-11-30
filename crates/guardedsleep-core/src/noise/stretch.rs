//! The noisy stretch in progress: from the first loud sample to the release.

use super::RELEASE_MS;

/// The noisy stretch in progress: when it started and when it last had a loud sample.
#[derive(Debug, Clone, Default)]
pub(super) struct Stretch {
    pub(super) since: Option<u64>,
    pub(super) last_loud_at: Option<u64>,
}

impl Stretch {
    /// No loud sample for the release time: the stretch is over.
    pub(super) fn is_expired(&self, now_ms: u64) -> bool {
        self.last_loud_at
            .is_none_or(|t| now_ms.saturating_sub(t) >= RELEASE_MS)
    }

    pub(super) fn note_loud(&mut self, now_ms: u64) {
        self.last_loud_at = Some(now_ms);
        self.since.get_or_insert(now_ms);
    }

    pub(super) fn lasted_ms(&self, now_ms: u64) -> Option<u64> {
        self.since.map(|s| now_ms.saturating_sub(s))
    }
}
