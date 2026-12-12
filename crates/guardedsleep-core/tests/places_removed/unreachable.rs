//! After 24 hours without an answer the parent shows a calm hint; the timer lives in the core.

use crate::common::*;
use crate::support::*;
use guardedsleep_core::protocol::Role;

const DAY_MS: u64 = 86_400_000;

fn lone_parent() -> World {
    let mut w = World::empty();
    // The baby device is never started: it is off.
    w.add_node(pinned_cfg(Role::Baby, false, None));
    w.add_node(pinned_cfg(Role::Parent, true, None));
    w.start(PARENT, 2);
    w
}

// spec: connection-status/calm-hint-failure-guard
// spec: parent-manager/baby-unit-never-reached-hint
#[test]
fn a_parent_without_an_answer_for_24_hours_shows_the_calm_hint_and_keeps_the_pairing() {
    let mut w = lone_parent();
    w.advance_by(DAY_MS - 60_000, 10_000);
    assert_ne!(w.status(PARENT).cause.as_deref(), Some("baby_unreachable"));
    let (lost, level) = (
        w.count_events(PARENT, 0, is_link_lost),
        w.status(PARENT).level,
    );
    w.advance_by(120_000, 10_000);
    assert_eq!(w.status(PARENT).cause.as_deref(), Some("baby_unreachable"));
    assert_eq!(w.status(PARENT).level, level, "no level change");
    assert_eq!(
        w.count_events(PARENT, 0, is_link_lost),
        lost,
        "no new alarm"
    );
    assert_eq!(cleared(&w, PARENT), 0, "the pairing stays");
    assert_eq!(removed_events(&w, PARENT), 0, "no claim of a removal");
}

// spec: parent-manager/baby-unit-never-reached-hint
#[test]
fn a_concrete_cause_keeps_winning_over_the_day_hint() {
    let mut w = lone_parent();
    w.set_net(PARENT, false);
    w.advance_by(DAY_MS + 120_000, 10_000);
    assert_eq!(
        w.status(PARENT).cause.as_deref(),
        Some("server_unreachable")
    );

    let mut w = World::blocked_media();
    w.start_both();
    w.advance_by(DAY_MS + 120_000, 10_000);
    assert_eq!(w.status(PARENT).cause.as_deref(), Some("media_blocked"));
}
