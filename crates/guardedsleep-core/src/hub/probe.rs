//! The probe-tone window of the hub (`multi-parent-pairings`, design 4.1): while parent A's test
//! alert writes its tone into the shared capture, every other link stays closed, until the tone
//! and its tail are over.

use super::LinkId;

use crate::link::{PROBE_TAIL_MS, PROBE_TONE_MS};

/// Who runs the tone and until when the other links stay closed (the tone's end plus the tail).
#[derive(Debug, Default)]
pub(super) struct ProbeWindow {
    owner: Option<LinkId>,
    until: u64,
}

impl ProbeWindow {
    /// A test starts its tone. A tone that is running is not restarted.
    pub(super) fn start(&mut self, owner: LinkId, now: u64) {
        if self.owner.is_none() {
            self.owner = Some(owner);
            self.until = now.saturating_add(PROBE_TONE_MS + PROBE_TAIL_MS);
        }
    }

    /// Whether `link` is held closed at `now`: any link but the owner, until the window ends.
    pub(super) fn holds(&self, link: LinkId, now: u64) -> bool {
        self.owner.is_some_and(|o| o != link) && now < self.until
    }

    /// The owner's link closed its audio (the tone ended or the link dropped): the tail still
    /// holds the other links, and never longer than the window was.
    pub(super) fn owner_closed(&mut self, owner: LinkId, now: u64) {
        if self.owner == Some(owner) {
            self.until = self.until.min(now.saturating_add(PROBE_TAIL_MS));
        }
    }

    /// Whether the window is over at `now` and the held links may open (true once, then idle).
    pub(super) fn take_end(&mut self, now: u64) -> bool {
        if self.owner.is_some() && now >= self.until {
            self.owner = None;
            return true;
        }
        false
    }

    /// A hub restart clears everything.
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: LinkId = LinkId(0);
    const B: LinkId = LinkId(1);

    // spec: audio-monitoring/test-during-noise
    #[test]
    fn the_other_link_is_held_until_the_tone_and_its_tail_are_over() {
        let mut w = ProbeWindow::default();
        assert!(!w.holds(B, 10_000), "no test, no hold");
        w.start(A, 10_000);
        let end = 10_000 + PROBE_TONE_MS + PROBE_TAIL_MS;
        assert!(w.holds(B, 10_000));
        assert!(w.holds(B, end - 1), "held up to the last ms of the tail");
        assert!(!w.holds(B, end), "free once the tail has passed");
        assert!(!w.holds(A, 10_500), "the asking link is never held");
    }

    #[test]
    fn the_end_is_reported_once() {
        let mut w = ProbeWindow::default();
        assert!(!w.take_end(0), "nothing to end without a test");
        w.start(A, 1_000);
        assert!(!w.take_end(1_000 + PROBE_TONE_MS), "the tail is not over");
        assert!(w.take_end(1_000 + PROBE_TONE_MS + PROBE_TAIL_MS));
        assert!(!w.take_end(9_000), "the held links open once");
    }

    #[test]
    fn a_second_test_does_not_restart_a_running_tone() {
        let mut w = ProbeWindow::default();
        w.start(A, 1_000);
        w.start(A, 2_000);
        assert!(!w.holds(B, 1_000 + PROBE_TONE_MS + PROBE_TAIL_MS));
    }

    // The owner's drop mid-tone: nobody hears a half tone, so the tail still counts.
    #[test]
    fn the_owner_dropping_shortens_the_window_to_the_tail() {
        let mut w = ProbeWindow::default();
        w.start(A, 1_000);
        w.owner_closed(A, 2_000);
        assert!(w.holds(B, 2_000 + PROBE_TAIL_MS - 1));
        assert!(!w.holds(B, 2_000 + PROBE_TAIL_MS));
    }

    #[test]
    fn a_restart_clears_the_window() {
        let mut w = ProbeWindow::default();
        w.start(A, 1_000);
        w.clear();
        assert!(!w.holds(B, 1_001));
        assert!(!w.take_end(9_000));
    }
}
