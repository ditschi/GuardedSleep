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
