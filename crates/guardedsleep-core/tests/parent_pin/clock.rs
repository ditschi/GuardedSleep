//! The clock skew hint.

use crate::common::*;
use guardedsleep_core::link::{LinkInput, LinkState};

fn clock_pair(baby_s: u64, parent_s: u64) -> World {
    let mut w = World::pair(&PSK_A, &PSK_A);
    // The parent joins the room only after both clocks were reported, so its first `here` has one.
    w.nodes[PARENT].net_up = false;
    w.start(BABY, 1);
    w.input(BABY, LinkInput::WallClock { unix_s: baby_s });
    w.start(PARENT, 2);
    w.input(PARENT, LinkInput::WallClock { unix_s: parent_s });
    w.set_net(PARENT, true);
    w.advance(10_000);
    w
}

#[test]
fn clocks_more_than_ten_minutes_apart_raise_the_hint_on_both_devices() {
    let w = clock_pair(1_000_000, 1_000_000 + 11 * 60);
    for n in [BABY, PARENT] {
        assert_eq!(
            w.count_events(n, 0, hint("clock_skew", true)),
            1,
            "node {n}"
        );
        assert_eq!(w.state(n), LinkState::Connected, "a skew is not an outage");
    }
}

#[test]
fn clocks_within_ten_minutes_raise_nothing() {
    let w = clock_pair(1_000_000, 1_000_000 + 9 * 60);
    for n in [BABY, PARENT] {
        assert_eq!(w.count_events(n, 0, is_hint), 0);
    }
}

#[test]
fn a_difference_of_601_seconds_raises_the_hint_and_600_seconds_does_not() {
    // spec: link-supervision/clocks-of-the-two-devices-disagree
    let skewed = clock_pair(1_000_000, 1_000_000 + 601);
    let level = clock_pair(1_000_000, 1_000_000 + 600);
    for n in [BABY, PARENT] {
        assert_eq!(
            skewed.count_events(n, 0, hint("clock_skew", true)),
            1,
            "601 s on {n}"
        );
        assert_eq!(level.count_events(n, 0, is_hint), 0, "600 s on {n}");
        for w in [&skewed, &level] {
            assert_eq!(w.state(n), LinkState::Connected);
            assert_eq!(w.status(n).level, 0);
        }
    }
}
