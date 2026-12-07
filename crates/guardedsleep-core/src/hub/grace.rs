//! The hub's release rules (`multi-parent-pairings`, design section 2: Release, Grace, Last
//! parent). Pure bookkeeping over what the hub sees of each link: no link is touched here, the
//! hub executes the returned [`Step`]s.

use super::LinkId;

/// How long a trusted link that went down may recover while another link is trusted.
pub const PARENT_GRACE_MS: u64 = 300_000;

/// What the hub sees of one link right now.
#[derive(Clone, Copy)]
pub(super) struct View {
    /// A trusted, open connection to the parent.
    pub open: bool,
    /// The parent announced a deliberate stop.
    pub peer_stopped: bool,
}

/// What the hub has to do to a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    /// Close it without a stop notice.
    Release(LinkId),
    /// Start it again: no parent is trusted any more, so any connection beats none.
    Reopen(LinkId),
}

#[derive(Clone, Copy, Default)]
struct Slot {
    was_open: bool,
    /// Open at some point of this run.
    trusted: bool,
    /// The grace period of a trusted link that went down, from when the hub saw it down.
    down_at: Option<u64>,
    released: bool,
}

#[derive(Default)]
pub(super) struct Grace {
    slots: Vec<Slot>,
}

impl Grace {
    pub fn new(links: usize) -> Self {
        Self {
            slots: vec![Slot::default(); links],
        }
    }

    pub fn clear(&mut self) {
        self.slots.fill(Slot::default());
    }

    pub fn is_released(&self, link: LinkId) -> bool {
        self.slots
            .get(usize::from(link.0))
            .is_some_and(|s| s.released)
    }

    /// The steps for the links as they are at `now`.
    pub fn observe(&mut self, now: u64, views: &[View]) -> Vec<Step> {
        for (slot, view) in self.slots.iter_mut().zip(views) {
            if view.open {
                slot.trusted = true;
                slot.down_at = None;
            } else if slot.was_open {
                slot.down_at = Some(now);
            }
            slot.was_open = view.open;
        }
        if views.iter().any(|v| v.open) {
            self.release_due(now, views)
        } else {
            self.last_parent_gone()
        }
    }

    /// Some link is trusted: a trusted link that is down gets its grace period (a new one when
    /// the last trusted link had cancelled it), and the links whose time is up or whose parent
    /// stopped on purpose are released.
    fn release_due(&mut self, now: u64, views: &[View]) -> Vec<Step> {
        let mut steps = Vec::new();
        for (i, (slot, view)) in self.slots.iter_mut().zip(views).enumerate() {
            if view.open || slot.released {
                continue;
            }
            if slot.trusted && slot.down_at.is_none() {
                slot.down_at = Some(now);
            }
            let expired = slot
                .down_at
                .is_some_and(|t| now.saturating_sub(t) >= PARENT_GRACE_MS);
            if expired || view.peer_stopped {
                slot.released = true;
                slot.down_at = None;
                if let Ok(n) = u8::try_from(i) {
                    steps.push(Step::Release(LinkId(n)));
                }
            }
        }
        steps
    }

    /// No link is trusted: running grace timers are cancelled, nothing is released and the links
    /// released before reopen.
    fn last_parent_gone(&mut self) -> Vec<Step> {
        let mut steps = Vec::new();
        for (i, slot) in self.slots.iter_mut().enumerate() {
            slot.down_at = None;
            if slot.released {
                slot.released = false;
                if let Ok(n) = u8::try_from(i) {
                    steps.push(Step::Reopen(LinkId(n)));
                }
            }
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn view(open: bool, peer_stopped: bool) -> View {
        View {
            open,
            peer_stopped: peer_stopped && !open,
        }
    }

    proptest! {
        /// Whatever the order of drops and returns, no link is released at a moment when no link
        /// is trusted, and a released link is never released twice without a reopen between.
        #[test]
        fn no_link_is_released_while_no_link_is_trusted(
            steps in proptest::collection::vec(
                (0u64..400_000, any::<bool>(), any::<bool>(), any::<bool>(), any::<bool>()),
                1..60,
            )
        ) {
            let mut g = Grace::new(2);
            let mut now = 0;
            let mut released = [false; 2];
            for (dt, a_open, b_open, a_stopped, b_stopped) in steps {
                now += dt;
                let views = [view(a_open, a_stopped), view(b_open, b_stopped)];
                let any_open = a_open || b_open;
                for step in g.observe(now, &views) {
                    match step {
                        Step::Release(id) => {
                            prop_assert!(any_open, "released with no trusted link");
                            prop_assert!(!released[usize::from(id.0)], "released twice");
                            released[usize::from(id.0)] = true;
                        }
                        Step::Reopen(id) => {
                            prop_assert!(!any_open);
                            prop_assert!(released[usize::from(id.0)]);
                            released[usize::from(id.0)] = false;
                        }
                    }
                }
                if !any_open {
                    prop_assert!(released.iter().all(|r| !r), "released links stay closed with no parent");
                }
            }
        }
    }

    #[test]
    fn a_link_down_while_another_is_trusted_is_released_after_the_grace_period() {
        let mut g = Grace::new(2);
        g.observe(0, &[view(true, false), view(true, false)]);
        assert!(
            g.observe(10, &[view(true, false), view(false, false)])
                .is_empty()
        );
        let late = 10 + PARENT_GRACE_MS;
        assert_eq!(
            g.observe(late, &[view(true, false), view(false, false)]),
            vec![Step::Release(LinkId(1))]
        );
    }

    #[test]
    fn the_last_trusted_link_dropping_cancels_the_timer_and_starts_a_new_one_later() {
        let mut g = Grace::new(2);
        g.observe(0, &[view(true, false), view(true, false)]);
        g.observe(10, &[view(false, false), view(true, false)]);
        // B drops too before A's time is up: nothing is released, even long after.
        g.observe(100_000, &[view(false, false), view(false, false)]);
        assert!(
            g.observe(
                10 + PARENT_GRACE_MS + 1,
                &[view(false, false), view(false, false)]
            )
            .is_empty()
        );
        // A returns: B, still down, starts a new grace period.
        let back = 10 + PARENT_GRACE_MS + 2;
        assert!(
            g.observe(back, &[view(true, false), view(false, false)])
                .is_empty()
        );
        assert_eq!(
            g.observe(
                back + PARENT_GRACE_MS,
                &[view(true, false), view(false, false)]
            ),
            vec![Step::Release(LinkId(1))]
        );
    }

    #[test]
    fn a_deliberate_stop_is_released_at_once_only_while_another_link_is_trusted() {
        let mut g = Grace::new(2);
        g.observe(0, &[view(true, false), view(true, false)]);
        assert_eq!(
            g.observe(5, &[view(true, false), view(false, true)]),
            vec![Step::Release(LinkId(1))]
        );
        let mut alone = Grace::new(2);
        alone.observe(0, &[view(true, false), view(false, false)]);
        assert!(
            alone
                .observe(5, &[view(false, true), view(false, false)])
                .is_empty()
        );
    }

    #[test]
    fn released_links_reopen_when_no_link_is_trusted_any_more() {
        let mut g = Grace::new(2);
        g.observe(0, &[view(true, false), view(true, false)]);
        g.observe(5, &[view(true, false), view(false, true)]);
        assert_eq!(
            g.observe(9, &[view(false, false), view(false, false)]),
            vec![Step::Reopen(LinkId(1))]
        );
    }
}
