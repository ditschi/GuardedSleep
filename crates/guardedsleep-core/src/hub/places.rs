//! The place rule of `baby-hub-five-parents`: at most [`MAX_TRUSTED_PARENT_LINKS`] parent links are
//! trusted at once, the first proven link wins, and a link that is down keeps its place for the
//! grace period while another link is trusted.

use super::LinkId;
use super::grace::PARENT_GRACE_MS;

/// How many parent links may be trusted at the same time (design section 1).
pub const MAX_TRUSTED_PARENT_LINKS: usize = 2;

/// What the rule sees of one saved link: whether it is trusted now (a live, verified connection)
/// and, if not, since when it is down.
#[derive(Clone, Copy, Debug)]
pub(super) struct SlotView {
    pub(super) trusted: bool,
    pub(super) down_since: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Decision {
    Admit,
    Refuse,
}

/// Whether `slot` (the `index`-th) holds a grace claim at `now`: it is down for less than the
/// grace period, and some other link is trusted (with nobody trusted no place is held).
fn holds_claim(slots: &[SlotView], index: usize, now: u64) -> bool {
    let Some(slot) = slots.get(index) else {
        return false;
    };
    let alive = slot
        .down_since
        .is_some_and(|t| !slot.trusted && now.saturating_sub(t) < PARENT_GRACE_MS);
    alive
        && slots
            .iter()
            .enumerate()
            .any(|(i, s)| i != index && s.trusted)
}

/// Whether the proven link `link` may take a trusted place at `now`: refused when two other links
/// are trusted, or when it holds no claim of its own and the trusted links plus the other
/// claim holders fill the places.
pub(super) fn places(slots: &[SlotView], link: LinkId, now: u64) -> Decision {
    let me = usize::from(link.0);
    let trusted_others = slots
        .iter()
        .enumerate()
        .filter(|(i, s)| *i != me && s.trusted)
        .count();
    if trusted_others >= MAX_TRUSTED_PARENT_LINKS {
        return Decision::Refuse;
    }
    if holds_claim(slots, me, now) {
        return Decision::Admit;
    }
    let holders = (0..slots.len())
        .filter(|i| *i != me && holds_claim(slots, *i, now))
        .count();
    if trusted_others + holders >= MAX_TRUSTED_PARENT_LINKS {
        Decision::Refuse
    } else {
        Decision::Admit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::time::Duration;

    const NOW: u64 = 10_000_000;

    /// 1 s: the time most links of the examples went down before `NOW`.
    const A_SECOND: Duration = Duration::from_secs(1);
    const GRACE: Duration = Duration::from_millis(PARENT_GRACE_MS);

    const TRUSTED: SlotView = SlotView {
        trusted: true,
        down_since: None,
    };
    const NEVER: SlotView = SlotView {
        trusted: false,
        down_since: None,
    };

    /// A link that went down `ago` before `NOW`.
    fn down(ago: Duration) -> SlotView {
        SlotView {
            trusted: false,
            down_since: Some(NOW - u64::try_from(ago.as_millis()).unwrap_or(u64::MAX)),
        }
    }

    fn decide(slots: &[SlotView], link: LinkId) -> Decision {
        places(slots, link, NOW)
    }

    /// 1 to 5 saved links with one of them as the proven link.
    fn fleet_and_link(
        slot: impl Strategy<Value = SlotView> + 'static,
    ) -> impl Strategy<Value = (Vec<SlotView>, LinkId)> {
        proptest::collection::vec(slot, 3..=5).prop_flat_map(|slots| {
            let n = u8::try_from(slots.len()).unwrap_or(u8::MAX);
            (Just(slots), (0..n).prop_map(LinkId))
        })
    }

    fn any_slot() -> impl Strategy<Value = SlotView> {
        (any::<bool>(), proptest::option::of(0u64..=NOW + 1_000)).prop_map(|(trusted, down)| {
            SlotView {
                trusted,
                down_since: if trusted { None } else { down },
            }
        })
    }

    fn trusted_others(slots: &[SlotView], link: LinkId) -> usize {
        let me = usize::from(link.0);
        slots
            .iter()
            .enumerate()
            .filter(|(i, s)| *i != me && s.trusted)
            .count()
    }

    #[test]
    fn a_link_in_its_grace_period_is_admitted_although_the_places_are_otherwise_full() {
        // Another parent is trusted and a third link holds a claim too: without a claim of its
        // own link 0 would find the two places full.
        assert_eq!(
            decide(&[down(A_SECOND), TRUSTED, down(A_SECOND)], LinkId(0)),
            Decision::Admit
        );
    }

    #[test]
    fn a_link_without_a_claim_is_refused_when_a_trusted_link_and_a_claim_holder_fill_the_places() {
        assert_eq!(
            decide(&[NEVER, TRUSTED, down(A_SECOND)], LinkId(0)),
            Decision::Refuse
        );
    }

    #[test]
    fn a_claim_lasts_until_the_grace_period_is_over_to_the_millisecond() {
        let ms = Duration::from_millis(1);
        let slots = |ago| [down(ago), TRUSTED, down(A_SECOND)];
        assert_eq!(decide(&slots(GRACE - ms), LinkId(0)), Decision::Admit);
        assert_eq!(decide(&slots(GRACE), LinkId(0)), Decision::Refuse);
        assert_eq!(decide(&slots(GRACE + ms), LinkId(0)), Decision::Refuse);
    }

    #[test]
    fn a_down_link_holds_no_place_while_nobody_is_trusted() {
        // Nobody is trusted, so the two links that are down hold nothing against the third.
        assert_eq!(
            decide(&[NEVER, down(A_SECOND), down(2 * A_SECOND)], LinkId(0)),
            Decision::Admit
        );
    }

    #[test]
    fn a_claim_holder_beside_two_places_taken_by_trusted_links_is_refused() {
        assert_eq!(
            decide(&[down(A_SECOND), TRUSTED, TRUSTED], LinkId(0)),
            Decision::Refuse
        );
    }

    #[test]
    fn a_link_that_is_trusted_holds_no_claim_even_with_a_down_time() {
        // A trusted link that still carries an old down time must not count twice.
        let both = SlotView {
            down_since: down(A_SECOND).down_since,
            ..TRUSTED
        };
        let proven = LinkId(0);
        assert_eq!(
            decide(&[NEVER, both, down(A_SECOND)], proven),
            Decision::Refuse
        );
        assert_eq!(decide(&[NEVER, both, NEVER], proven), Decision::Admit);
    }

    #[test]
    fn the_constants_keep_their_documented_relations() {
        assert_eq!(super::super::MAX_SAVED_PARENT_LINKS, 10);
        assert_eq!(MAX_TRUSTED_PARENT_LINKS, 2);
    }

    proptest! {
        // spec: link-supervision/grace-keeps-dad-s-place
        #[test]
        fn a_third_link_is_never_admitted_beside_two_trusted(
            (slots, link) in fleet_and_link(any_slot()),
        ) {
            if trusted_others(&slots, link) >= MAX_TRUSTED_PARENT_LINKS {
                prop_assert_eq!(decide(&slots, link), Decision::Refuse);
            }
        }

        #[test]
        fn nobody_trusted_means_the_proven_link_is_admitted(
            (slots, link) in fleet_and_link(Just(down(Duration::from_millis(1)))),
        ) {
            prop_assert_eq!(decide(&slots, link), Decision::Admit);
        }

        #[test]
        fn a_grace_claim_counts_only_while_another_link_is_trusted(
            (slots, link) in fleet_and_link(Just(down(A_SECOND))),
        ) {
            // Nobody is trusted: every down link's claim is void, so any proven link is admitted.
            prop_assert_eq!(decide(&slots, link), Decision::Admit);
        }

        #[test]
        fn proven_links_in_any_order_never_yield_three_trusted(
            (mut slots, _) in fleet_and_link(Just(NEVER)),
            order in proptest::collection::vec(0u8..5, 3..12),
        ) {
            let n = u8::try_from(slots.len()).unwrap_or(u8::MAX);
            for pick in order {
                let link = LinkId(pick % n);
                if decide(&slots, link) == Decision::Admit {
                    slots[usize::from(link.0)].trusted = true;
                }
                prop_assert!(slots.iter().filter(|s| s.trusted).count() <= MAX_TRUSTED_PARENT_LINKS);
            }
        }
    }
}
