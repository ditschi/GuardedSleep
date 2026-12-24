//! The hub's release rules (`multi-parent-pairings`, design section 2: Release, Join window,
//! Grace, Last parent, Rejoin, Resume). Pure bookkeeping over what the hub sees of each link: no
//! link is touched here, the hub executes the returned [`Step`]s.

use super::{LinkId, LinkResume};

fn nothing_to_resume(resume: &[LinkResume]) -> bool {
    resume.iter().all(|r| !r.in_grace && !r.trusted_in_session)
}

/// How long a trusted link that went down may recover while another link is trusted.
pub const PARENT_GRACE_MS: u64 = 300_000;
/// How long a link that is not trusted yet may join after the first parent is trusted.
pub const JOIN_WINDOW_MS: u64 = 120_000;
/// How long `reopen_join` opens the released links.
pub const REJOIN_WINDOW_MS: u64 = 120_000;
/// A released link that was trusted in this session opens its mailboxes for this long ...
pub const RELEASED_PROBE_OPEN_MS: u64 = 60_000;
/// ... every this long (start to start), so its parent can come back alone.
pub const RELEASED_PROBE_EVERY_MS: u64 = 600_000;

/// How many rejoins the parent links may ask for per session; the unlocked baby UI is not limited
/// (`baby-hub-five-parents`, design section 3, "Limits").
pub const MAX_PARENT_REJOINS: u8 = 6;

/// A moment on the hub's monotonic millisecond clock.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct At(pub u64);

impl At {
    pub(super) fn plus(self, ms: u64) -> Self {
        Self(self.0.saturating_add(ms))
    }

    /// Milliseconds from `earlier` to this moment (zero when `earlier` is later).
    pub(super) fn since(self, earlier: Self) -> u64 {
        self.0.saturating_sub(earlier.0)
    }
}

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
    /// Close it without a stop notice and tell the platform.
    Release(LinkId),
    /// Start it again for good: no parent is trusted any more, so any connection beats none.
    Reopen(LinkId),
    /// A refused link (its parent heard `places_full`): released like a link whose time is up, but
    /// the platform learns why, and its window ends.
    Refuse(LinkId),
    /// Start a released link for a probe or rejoin window.
    Open(LinkId),
    /// The window of a released link is over: close it again, quietly.
    Close(LinkId),
}

#[derive(Clone, Copy, Default)]
struct Slot {
    was_open: bool,
    /// Open at some point of this session (`trusted_in_session`).
    trusted: bool,
    /// The grace period of a trusted link that went down, from when the hub saw it down.
    down_at: Option<At>,
    released: bool,
    /// The member was forgotten: a tombstone that no rule looks at again.
    forgotten: bool,
    /// A released link whose mailboxes are open until then (probe or rejoin window).
    open_until: Option<At>,
    /// When a released link that was trusted opens its mailboxes next.
    next_probe: Option<At>,
}

impl Slot {
    /// Not trusted yet, not released and not forgotten: the join window's end releases it.
    fn never_trusted_and_live(&self) -> bool {
        !self.trusted && !self.released && !self.forgotten
    }
}

#[derive(Default)]
pub(super) struct Grace {
    slots: Vec<Slot>,
    /// When the join window closes; none after a resume, until a parent is trusted.
    join_until: Option<At>,
    /// Some link was open at the last look.
    had_open: bool,
    /// A resumed hub whose links in grace have not been seen open yet: nothing reopens before.
    hold: bool,
    /// The end of the rejoin window that is open, if any.
    rejoin_until: At,
}

impl Grace {
    pub fn new(links: usize) -> Self {
        Self {
            slots: vec![Slot::default(); links],
            ..Self::default()
        }
    }

    /// A fresh start: everything forgotten, the join window opens.
    pub fn clear(&mut self, now: At) {
        for slot in &mut self.slots {
            *slot = Slot {
                forgotten: slot.forgotten,
                ..Slot::default()
            };
        }
        self.join_until = Some(now.plus(JOIN_WINDOW_MS));
        self.had_open = false;
        self.hold = false;
        self.rejoin_until = At::default();
    }

    /// A start that resumes a session after process death: the join window is over, links in
    /// grace go on with their grace period, released links keep their probe (due at once) or stay
    /// closed when they were never trusted.
    ///
    /// Bits that are all false resume nothing (no link was ever trusted): that start is a fresh one
    /// and keeps its join window, so any new connection beats none.
    pub fn resume(&mut self, now: At, resume: &[LinkResume]) {
        if nothing_to_resume(resume) {
            return;
        }
        self.join_until = None;
        for (slot, r) in self
            .slots
            .iter_mut()
            .zip(resume)
            .filter(|(s, _)| !s.forgotten)
        {
            slot.trusted = r.in_grace || r.trusted_in_session;
            if r.in_grace {
                slot.down_at = Some(now);
                self.hold = true;
            } else {
                slot.released = true;
                slot.next_probe = slot.trusted.then_some(now);
            }
        }
    }

    /// The bits to persist: a trusted link that is not released is in grace or open.
    pub fn resume_bits(&self) -> Vec<LinkResume> {
        self.slots
            .iter()
            .map(|s| LinkResume {
                in_grace: s.trusted && !s.released,
                trusted_in_session: s.trusted,
            })
            .collect()
    }

    /// A member joined by invite at index `id` (ids burned before it stay forgotten gaps): it
    /// counts as trusted, so no join window releases it; a grace period applies until it is open.
    pub fn grow(&mut self, id: LinkId) {
        let gap = Slot {
            forgotten: true,
            ..Slot::default()
        };
        self.slots.resize(usize::from(id.0), gap);
        self.slots.push(Slot {
            trusted: true,
            ..Slot::default()
        });
    }

    /// The member is forgotten for good: no rule releases, opens or counts it again.
    pub fn forget(&mut self, link: LinkId) {
        if let Some(slot) = self.slots.get_mut(usize::from(link.0)) {
            *slot = Slot {
                forgotten: true,
                ..Slot::default()
            };
        }
    }

    /// The member became a tombstone: released and never trusted, so only a join or rejoin window
    /// opens it and no probe does.
    pub fn tombstone(&mut self, link: LinkId) {
        if let Some(slot) = self.slots.get_mut(usize::from(link.0)) {
            *slot = Slot {
                released: true,
                ..Slot::default()
            };
        }
    }

    pub fn is_released(&self, link: LinkId) -> bool {
        self.slot(link).is_some_and(|s| s.released)
    }

    /// Released and not open for a window: the hub does not start it.
    pub fn is_parked(&self, link: LinkId) -> bool {
        self.slot(link)
            .is_some_and(|s| s.released && s.open_until.is_none())
    }

    /// Since when a trusted link that is not released is down (its grace period runs).
    pub fn down_since(&self, link: LinkId) -> Option<u64> {
        self.slot(link).and_then(|s| s.down_at).map(|t| t.0)
    }

    fn slot(&self, link: LinkId) -> Option<&Slot> {
        self.slots.get(usize::from(link.0))
    }

    /// The steps for the links as they are at `now`.
    pub fn observe(&mut self, now: At, views: &[View]) -> Vec<Step> {
        self.track(now, views);
        let any_open = views.iter().any(|v| v.open);
        let first = any_open && !self.had_open;
        self.had_open = any_open;
        if any_open {
            self.hold = false;
            if first {
                self.extend_join_window(now);
            }
            let mut steps = self.release_due(now, views);
            self.release_never_trusted(now, &mut steps);
            self.probes(now, &mut steps);
            steps
        } else if self.hold {
            let mut steps = Vec::new();
            self.probes(now, &mut steps);
            steps
        } else {
            self.last_parent_gone()
        }
    }

    /// An open link is trusted from now on; one that was open and is not any more starts down.
    fn track(&mut self, now: At, views: &[View]) {
        for (slot, view) in self
            .slots
            .iter_mut()
            .zip(views)
            .filter(|(s, _)| !s.forgotten)
        {
            if view.open {
                *slot = Slot {
                    was_open: true,
                    trusted: true,
                    ..Slot::default()
                };
            } else if slot.was_open {
                slot.down_at = Some(now);
                slot.was_open = false;
            }
        }
    }

    /// The first trusted link: the join window closes [`JOIN_WINDOW_MS`] later, never earlier than
    /// it did.
    fn extend_join_window(&mut self, now: At) {
        let end = now.plus(JOIN_WINDOW_MS);
        self.join_until = Some(self.join_until.map_or(end, |u| u.max(end)));
    }

    /// Whether a rejoin window (not a probe, not the join window) is open at `now`.
    pub fn rejoin_open(&self, now: At) -> bool {
        now < self.rejoin_until
    }

    /// Whether `reopen_join` would open a window now (none open, something released).
    pub fn can_rejoin(&self, now: At) -> bool {
        now >= self.rejoin_until && self.slots.iter().any(|s| s.released)
    }

    /// `reopen_join`: the released links open for [`REJOIN_WINDOW_MS`], unless a rejoin window is
    /// open already or nothing is released.
    pub fn reopen_join(&mut self, now: At) -> Vec<Step> {
        if now < self.rejoin_until || !self.slots.iter().any(|s| s.released) {
            return Vec::new();
        }
        let end = now.plus(REJOIN_WINDOW_MS);
        self.rejoin_until = end;
        let mut steps = Vec::new();
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if !slot.released {
                continue;
            }
            if slot.open_until.is_none() {
                steps.extend(link_at(i).map(Step::Open));
            }
            slot.open_until = Some(slot.open_until.map_or(end, |u| u.max(end)));
        }
        steps
    }

    /// The refusal of `link` ended: the link is released and its window is over, so a retrying
    /// parent costs one handshake per window. A probe it already had keeps its cadence; a link that
    /// was never trusted gets none. Nothing happens for a link that is released already or unknown.
    pub fn refuse(&mut self, link: LinkId) -> Option<Step> {
        let slot = self.slots.get_mut(usize::from(link.0))?;
        if slot.released && slot.open_until.is_none() {
            return None;
        }
        slot.released = true;
        slot.down_at = None;
        slot.open_until = None;
        Some(Step::Refuse(link))
    }

    /// Some link is trusted: a trusted link that is down gets its grace period (a new one when
    /// the last trusted link had cancelled it), and the links whose time is up or whose parent
    /// stopped on purpose are released.
    fn release_due(&mut self, now: At, views: &[View]) -> Vec<Step> {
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
                .is_some_and(|t| now.since(t) >= PARENT_GRACE_MS);
            if expired || view.peer_stopped {
                slot.released = true;
                slot.down_at = None;
                // A trusted parent may come back alone: the probe opens at once, then every
                // [`RELEASED_PROBE_EVERY_MS`].
                slot.next_probe = slot.trusted.then_some(now);
                steps.extend(link_at(i).map(Step::Release));
            }
        }
        steps
    }

    /// The join window is over: the links that were never trusted are released for good (until a
    /// rejoin or until no parent is left).
    fn release_never_trusted(&mut self, now: At, steps: &mut Vec<Step>) {
        if !self.join_until.is_some_and(|u| now >= u) {
            return;
        }
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if slot.never_trusted_and_live() {
                slot.released = true;
                steps.extend(link_at(i).map(Step::Release));
            }
        }
    }

    /// The windows of the released links: one that ran out closes, a trusted link's probe that is
    /// due opens.
    fn probes(&mut self, now: At, steps: &mut Vec<Step>) {
        for (i, slot) in self
            .slots
            .iter_mut()
            .enumerate()
            .filter(|(_, s)| s.released)
        {
            match slot.open_until {
                Some(end) if now >= end => {
                    slot.open_until = None;
                    steps.extend(link_at(i).map(Step::Close));
                }
                None if slot.next_probe.is_some_and(|t| now >= t) => {
                    slot.open_until = Some(now.plus(RELEASED_PROBE_OPEN_MS));
                    slot.next_probe = Some(now.plus(RELEASED_PROBE_EVERY_MS));
                    steps.extend(link_at(i).map(Step::Open));
                }
                _ => {}
            }
        }
    }

    /// No link is trusted: running grace timers are cancelled and the links released before that
    /// were trusted tonight reopen at once. A link never trusted in this session stays closed, so a
    /// parent who never joined cannot take a place during a baby Wi-Fi blip.
    fn last_parent_gone(&mut self) -> Vec<Step> {
        let mut steps = Vec::new();
        for (i, slot) in self.slots.iter_mut().enumerate() {
            slot.down_at = None;
            if slot.released && slot.trusted {
                slot.released = false;
                slot.next_probe = None;
                // A link inside its window runs already.
                if slot.open_until.take().is_none() {
                    steps.extend(link_at(i).map(Step::Reopen));
                }
            }
        }
        steps
    }
}

fn link_at(i: usize) -> Option<LinkId> {
    u8::try_from(i).ok().map(LinkId)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const UP: View = View {
        open: true,
        peer_stopped: false,
    };
    const DOWN: View = View {
        open: false,
        peer_stopped: false,
    };
    const STOPPED: View = View {
        open: false,
        peer_stopped: true,
    };
    const IN_GRACE: LinkResume = LinkResume {
        in_grace: true,
        trusted_in_session: true,
    };
    const RELEASED_BEFORE: LinkResume = LinkResume {
        in_grace: false,
        trusted_in_session: true,
    };

    /// Both links trusted at 0 (a window that ran out long ago does not matter for them).
    fn both_trusted() -> Grace {
        let mut g = Grace::new(2);
        g.clear(At(0));
        g.observe(At(0), &[UP, UP]);
        g
    }

    /// A trusted at 10 ms, B never trusted, the join window run out: B is released.
    fn b_never_trusted_and_released() -> Grace {
        let mut g = Grace::new(2);
        g.clear(At(0));
        g.observe(At(10), &[UP, DOWN]);
        g.observe(At(10).plus(JOIN_WINDOW_MS), &[UP, DOWN]);
        g
    }

    // spec: parent-invite/mum-adds-grandma-s-tablet
    #[test]
    fn a_member_grown_by_invite_is_trusted_and_the_burned_ids_before_it_are_forgotten_gaps() {
        let mut g = Grace::new(1);
        g.grow(LinkId(3));
        assert_eq!(g.slots.len(), 4, "the member sits at its own index");
        assert!(
            g.slots[1].forgotten && g.slots[2].forgotten,
            "burned ids are gaps"
        );
        assert!(!g.slots[3].forgotten);
        assert!(
            g.slots[3].trusted,
            "no join window releases an invited member"
        );
        let bits = g.resume_bits();
        assert!(bits[3].in_grace && bits[3].trusted_in_session);
    }

    #[test]
    fn the_hub_constants_are_the_decided_ones() {
        assert_eq!(JOIN_WINDOW_MS, 120_000);
        assert_eq!(REJOIN_WINDOW_MS, 120_000);
        assert_eq!(PARENT_GRACE_MS, 300_000);
        assert_eq!(RELEASED_PROBE_OPEN_MS, 60_000);
        assert_eq!(RELEASED_PROBE_EVERY_MS, 600_000);
        const { assert!(RELEASED_PROBE_EVERY_MS > RELEASED_PROBE_OPEN_MS) };
    }

    proptest! {
        /// Whatever the order of drops and returns, no link is released at a moment when no link
        /// is trusted, a released link is never released twice without a reopen between, and no
        /// link trusted tonight stays released while no link is trusted.
        #[test]
        fn no_link_is_released_while_no_link_is_trusted(
            steps in proptest::collection::vec(
                (0u64..400_000, any::<bool>(), any::<bool>(), any::<bool>(), any::<bool>()),
                1..60,
            )
        ) {
            let mut g = Grace::new(2);
            g.clear(At(0));
            let mut now = At(0);
            let mut released = [false; 2];
            for (dt, a_open, b_open, a_stopped, b_stopped) in steps {
                now = now.plus(dt);
                let views = [
                    View { open: a_open, peer_stopped: a_stopped && !a_open },
                    View { open: b_open, peer_stopped: b_stopped && !b_open },
                ];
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
                        Step::Open(id) | Step::Close(id) => {
                            prop_assert!(g.is_released(id) || !any_open);
                        }
                        Step::Refuse(_) => prop_assert!(false, "only `refuse` refuses"),
                    }
                }
                if any_open {
                    // A parent that connected again is no longer released.
                    for (i, open) in [a_open, b_open].into_iter().enumerate() {
                        if open { released[i] = false; }
                    }
                } else {
                    // Only a link never trusted in this session stays released.
                    for (i, slot) in g.slots.iter().enumerate() {
                        prop_assert!(
                            !(slot.released && slot.trusted),
                            "a link trusted tonight stays closed with no parent"
                        );
                        released[i] = slot.released;
                    }
                }
            }
        }
    }

    #[test]
    fn a_link_down_while_another_is_trusted_is_released_after_the_grace_period() {
        let mut g = both_trusted();
        assert!(g.observe(At(10), &[UP, DOWN]).is_empty());
        let late = At(10).plus(PARENT_GRACE_MS);
        assert_eq!(g.observe(late, &[UP, DOWN])[0], Step::Release(LinkId(1)));
    }

    #[test]
    fn the_last_trusted_link_dropping_cancels_the_timer_and_starts_a_new_one_later() {
        let mut g = both_trusted();
        g.observe(At(10), &[DOWN, UP]);
        // B drops too before A's time is up: nothing is released, even long after.
        g.observe(At(100_000), &[DOWN, DOWN]);
        let after = At(10).plus(PARENT_GRACE_MS + 1);
        assert!(g.observe(after, &[DOWN, DOWN]).is_empty());
        // A returns: B, still down, starts a new grace period.
        let back = after.plus(1);
        assert!(g.observe(back, &[UP, DOWN]).is_empty());
        assert_eq!(
            g.observe(back.plus(PARENT_GRACE_MS), &[UP, DOWN])[0],
            Step::Release(LinkId(1))
        );
    }

    #[test]
    fn a_deliberate_stop_is_released_at_once_only_while_another_link_is_trusted() {
        let mut g = both_trusted();
        assert_eq!(
            g.observe(At(5), &[UP, STOPPED])[0],
            Step::Release(LinkId(1))
        );
        let mut alone = Grace::new(2);
        alone.clear(At(0));
        alone.observe(At(0), &[UP, DOWN]);
        assert!(alone.observe(At(5), &[STOPPED, DOWN]).is_empty());
    }

    #[test]
    fn a_never_trusted_released_link_stays_closed_when_no_link_is_trusted_any_more() {
        let mut g = b_never_trusted_and_released();
        assert!(g.is_released(LinkId(1)));
        assert!(g.observe(At(200_000), &[DOWN, DOWN]).is_empty());
        assert!(g.is_released(LinkId(1)));
    }

    #[test]
    fn a_link_trusted_tonight_and_released_starts_again_when_no_link_is_trusted_any_more() {
        let mut g = both_trusted();
        g.observe(At(5), &[UP, STOPPED]);
        // Its probe window ran out; the link is closed.
        g.observe(At(5).plus(RELEASED_PROBE_OPEN_MS), &[UP, DOWN]);
        assert!(g.is_released(LinkId(1)));
        assert_eq!(
            g.observe(At(200_000), &[DOWN, DOWN]),
            vec![Step::Reopen(LinkId(1))]
        );
    }

    #[test]
    fn a_link_inside_its_probe_window_runs_already_when_no_link_is_trusted_any_more() {
        let mut g = both_trusted();
        g.observe(At(5), &[UP, STOPPED]);
        assert!(g.observe(At(9), &[DOWN, DOWN]).is_empty());
        assert!(!g.is_released(LinkId(1)));
    }

    #[test]
    fn the_join_window_closes_two_minutes_after_the_first_trusted_link() {
        let mut g = Grace::new(2);
        g.clear(At(0));
        g.observe(At(30_000), &[UP, DOWN]);
        let end = At(30_000).plus(JOIN_WINDOW_MS);
        assert!(g.observe(At(end.0 - 1), &[UP, DOWN]).is_empty());
        assert_eq!(g.observe(end, &[UP, DOWN]), vec![Step::Release(LinkId(1))]);
    }

    #[test]
    fn a_link_released_after_it_was_trusted_probes_at_once_and_every_ten_minutes() {
        let mut g = both_trusted();
        let a_only = [UP, STOPPED];
        let t = At(100);
        assert_eq!(
            g.observe(t, &a_only),
            vec![Step::Release(LinkId(1)), Step::Open(LinkId(1))]
        );
        assert!(
            g.observe(t.plus(RELEASED_PROBE_OPEN_MS - 1), &a_only)
                .is_empty()
        );
        assert_eq!(
            g.observe(t.plus(RELEASED_PROBE_OPEN_MS), &a_only),
            vec![Step::Close(LinkId(1))]
        );
        assert_eq!(
            g.observe(t.plus(RELEASED_PROBE_EVERY_MS), &a_only),
            vec![Step::Open(LinkId(1))]
        );
    }

    #[test]
    fn a_never_trusted_link_is_never_probed_but_a_rejoin_opens_it_once_per_window() {
        let mut g = b_never_trusted_and_released();
        let a_only = [UP, DOWN];
        assert!(
            g.observe(At(10).plus(RELEASED_PROBE_EVERY_MS), &a_only)
                .is_empty()
        );
        let at = At(1_000_000);
        assert_eq!(g.reopen_join(at), vec![Step::Open(LinkId(1))]);
        assert!(g.reopen_join(at.plus(10_000)).is_empty(), "window is open");
        assert_eq!(
            g.observe(at.plus(REJOIN_WINDOW_MS), &a_only),
            vec![Step::Close(LinkId(1))]
        );
        assert_eq!(g.reopen_join(at.plus(REJOIN_WINDOW_MS + 1)).len(), 1);
    }

    #[test]
    fn a_rejoin_with_nothing_released_does_nothing() {
        let mut g = both_trusted();
        assert!(g.reopen_join(At(500)).is_empty());
        g.observe(At(600), &[UP, UP]);
        assert!(g.reopen_join(At(700)).is_empty());
    }

    #[test]
    fn a_resume_with_all_bits_false_is_a_fresh_start_with_its_join_window() {
        let mut g = Grace::new(2);
        g.clear(At(0));
        g.resume(At(0), &[LinkResume::default(); 2]);
        assert!(!g.is_parked(LinkId(0)) && !g.is_parked(LinkId(1)));
        // The window is still open: a late first connection keeps both links alive.
        assert!(g.observe(At(JOIN_WINDOW_MS - 1), &[DOWN, DOWN]).is_empty());
        assert!(!g.is_released(LinkId(0)) && !g.is_released(LinkId(1)));
    }

    #[test]
    fn a_resumed_hub_holds_its_links_in_grace_and_keeps_released_probes() {
        let mut g = Grace::new(3);
        g.clear(At(0));
        g.resume(At(0), &[IN_GRACE, RELEASED_BEFORE, LinkResume::default()]);
        assert!(g.is_parked(LinkId(1)) && g.is_parked(LinkId(2)) && !g.is_parked(LinkId(0)));
        // Nobody is open yet: the probe opens, the never-trusted link stays closed, nothing
        // reopens for good.
        assert_eq!(g.observe(At(0), &[DOWN; 3]), vec![Step::Open(LinkId(1))]);
        // The link in grace connects: its own grace is not touched by the join window.
        assert!(g.observe(At(10_000), &[UP, DOWN, DOWN]).is_empty());
    }

    #[test]
    fn a_refused_link_is_released_and_its_window_ends() {
        let mut g = b_never_trusted_and_released();
        let third = LinkId(1);
        let at = At(10).plus(JOIN_WINDOW_MS);
        assert_eq!(g.reopen_join(at), vec![Step::Open(third)]);
        assert!(!g.is_parked(third), "the rejoin window is open");
        assert_eq!(g.refuse(third), Some(Step::Refuse(third)));
        assert!(g.is_parked(third), "no window is left open");
        assert_eq!(g.refuse(third), None, "once");
        assert_eq!(g.refuse(LinkId(9)), None, "an unknown link");
    }

    /// The links that a release at the end of the join window would touch, from a start at 0 in
    /// which only link 0 is trusted.
    fn released_after_the_join_window(g: &mut Grace) -> Vec<Step> {
        g.observe(At(10), &[UP, DOWN, DOWN]);
        g.observe(At(10).plus(JOIN_WINDOW_MS), &[UP, DOWN, DOWN])
    }

    #[test]
    fn a_fresh_start_forgets_what_the_run_before_knew_but_not_a_forgotten_member() {
        let mut g = Grace::new(3);
        g.clear(At(0));
        g.forget(LinkId(2));
        released_after_the_join_window(&mut g);
        assert!(g.is_released(LinkId(1)));
        g.clear(At(1_000_000));
        assert!(
            !g.is_released(LinkId(1)),
            "the release belongs to the run before"
        );
        g.observe(At(1_000_010), &[UP, DOWN, DOWN]);
        let steps = g.observe(At(1_000_010).plus(JOIN_WINDOW_MS), &[UP, DOWN, DOWN]);
        assert_eq!(
            steps,
            vec![Step::Release(LinkId(1))],
            "the forgotten member is not released again"
        );
    }

    #[test]
    fn a_forgotten_member_is_no_longer_released_and_no_rule_touches_it_again() {
        let mut g = Grace::new(3);
        g.clear(At(0));
        released_after_the_join_window(&mut g);
        assert!(g.is_released(LinkId(1)) && g.is_released(LinkId(2)));
        g.forget(LinkId(2));
        assert!(!g.is_released(LinkId(2)));
        assert!(g.is_released(LinkId(1)), "the others keep their state");
        assert_eq!(g.reopen_join(At(500_000)), vec![Step::Open(LinkId(1))]);
    }

    #[test]
    fn a_member_forgotten_before_the_join_window_ends_is_not_released_with_it() {
        let mut g = Grace::new(3);
        g.clear(At(0));
        g.forget(LinkId(2));
        assert_eq!(
            released_after_the_join_window(&mut g),
            vec![Step::Release(LinkId(1))]
        );
    }

    #[test]
    fn a_trusted_link_that_went_down_reports_since_when_and_a_link_that_never_did_reports_none() {
        let mut g = both_trusted();
        assert_eq!(g.down_since(LinkId(0)), None);
        g.observe(At(5_000), &[DOWN, UP]);
        assert_eq!(g.down_since(LinkId(0)), Some(5_000));
        assert_eq!(g.down_since(LinkId(1)), None);
        assert_eq!(g.down_since(LinkId(7)), None, "an unknown link");
    }

    #[test]
    fn a_rejoin_is_possible_only_with_a_link_released_and_no_window_open() {
        let g = both_trusted();
        assert!(!g.can_rejoin(At(1_000)), "nothing is released");
        let mut g = b_never_trusted_and_released();
        let at = At(10).plus(JOIN_WINDOW_MS);
        assert!(g.can_rejoin(at));
        g.reopen_join(at);
        let end = at.plus(REJOIN_WINDOW_MS);
        assert!(!g.can_rejoin(at.plus(1)), "a window is open");
        assert!(!g.can_rejoin(At(end.0 - 1)));
        assert!(g.can_rejoin(end), "the window ends exactly at its end");
    }
}
