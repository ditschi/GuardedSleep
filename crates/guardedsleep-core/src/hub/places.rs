//! The place rule of `baby-hub-five-parents`: at most two parent links are trusted at once, and a
//! link that is down keeps its place for the grace period.
//!
//! RED-STUB: task 2.1 only. `places` admits everything so the tests below compile and fail on the
//! rule; task 2.2 replaces the body.

use super::LinkId;
use super::grace::PARENT_GRACE_MS;

/// What the rule sees of one saved link: whether it is trusted now and, if not, since when it is
/// down (a down link holds a grace claim only while another link is trusted).
#[allow(dead_code)] // RED-STUB: read by the real rule in task 2.2
#[derive(Clone, Copy, Debug)]
pub(super) struct SlotView {
    pub(super) trusted: bool,
    pub(super) down_since: Option<u64>,
}

#[allow(dead_code)] // RED-STUB: Refuse is built by the real rule in task 2.2
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Decision {
    Admit,
    Refuse,
}

/// Whether the proven link `link` may take a trusted place at `now`.
#[allow(dead_code)] // RED-STUB: wired in by task 2.2
pub(super) fn places(slots: &[SlotView], link: LinkId, now: u64) -> Decision {
    let _ = (slots, link, now, PARENT_GRACE_MS);
    Decision::Admit // RED-STUB: wrong on purpose
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const NOW: u64 = 10_000_000;

    fn slot_strategy() -> impl Strategy<Value = SlotView> {
        (any::<bool>(), proptest::option::of(0u64..=NOW + 1_000)).prop_map(|(trusted, down)| {
            SlotView {
                trusted,
                down_since: if trusted { None } else { down },
            }
        })
    }

    fn others(slots: &[SlotView], link: usize) -> impl Iterator<Item = &SlotView> {
        slots
            .iter()
            .enumerate()
            .filter(move |(i, _)| *i != link)
            .map(|(_, s)| s)
    }

    proptest! {
        // spec: link-supervision/grace-keeps-dad-s-place
        #[test]
        fn a_third_link_is_never_admitted_beside_two_trusted(
            slots in proptest::collection::vec(slot_strategy(), 3..=5),
            link in 0usize..5,
        ) {
            let link = link % slots.len();
            let trusted_others = others(&slots, link).filter(|s| s.trusted).count();
            let d = places(&slots, LinkId(link as u8), NOW);
            if trusted_others >= 2 {
                prop_assert_eq!(d, Decision::Refuse);
            }
        }

        #[test]
        fn nobody_trusted_means_the_proven_link_is_admitted(
            n in 1usize..=5,
            link in 0usize..5,
        ) {
            let slots = vec![SlotView { trusted: false, down_since: Some(NOW - 1) }; n];
            prop_assert_eq!(places(&slots, LinkId((link % n) as u8), NOW), Decision::Admit);
        }

        #[test]
        fn a_grace_claim_counts_only_while_another_link_is_trusted(
            n in 2usize..=5,
            link in 0usize..5,
        ) {
            // Nobody is trusted: every down link's claim is void, so any proven link is admitted.
            let slots = vec![SlotView { trusted: false, down_since: Some(NOW - 1_000) }; n];
            prop_assert_eq!(places(&slots, LinkId((link % n) as u8), NOW), Decision::Admit);
        }

        #[test]
        fn proven_links_in_any_order_never_yield_three_trusted(
            n in 3usize..=5,
            order in proptest::collection::vec(0usize..5, 3..12),
        ) {
            let mut slots = vec![SlotView { trusted: false, down_since: None }; n];
            for l in order {
                let l = l % n;
                if places(&slots, LinkId(l as u8), NOW) == Decision::Admit {
                    slots[l].trusted = true;
                }
                prop_assert!(slots.iter().filter(|s| s.trusted).count() <= 2);
            }
        }
    }
}
