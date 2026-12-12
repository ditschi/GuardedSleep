//! The baby side: a tombstone answers the removed parent's retry with the removed notice, once,
//! and never lets it hear audio or alerts.

use crate::common::*;
use crate::support::*;
use guardedsleep_core::link::{LinkEvent, LinkState};
use guardedsleep_core::protocol::Role;

/// How many DataChannel messages of `ty` node `n` sent.
fn data_of(w: &World, n: usize, ty: &str) -> usize {
    w.nodes[n]
        .data_sent
        .iter()
        .filter(|(_, m)| m["type"] == ty)
        .count()
}

fn tombstone_world() -> World {
    let mut w = World::empty();
    w.add_node(pinned_cfg(Role::Baby, false, Some(1_800_000_000)));
    w.add_node(pinned_cfg(Role::Parent, true, None));
    w.start(BABY, 1);
    w.start(PARENT, 2);
    w.advance(30_000);
    w
}

// spec: link-supervision/tombstone-answers-once
// spec: parent-manager/delivered
#[test]
fn a_tombstone_answers_the_retrying_parent_with_removed_and_nothing_else() {
    let w = tombstone_world();
    assert_eq!(data_of(&w, BABY, "places_removed"), 1, "one notice");
    assert!(data_of(&w, BABY, "baby_proof") == 0, "no proof of trust");
    assert!(data_of(&w, BABY, "pin_ack") == 0, "no acknowledgement");
    assert_eq!(
        w.count_events(BABY, 0, |e| matches!(e, LinkEvent::RefusedRemoved)),
        1
    );
    assert_eq!(removed_events(&w, PARENT), 1, "the parent verified it");
    assert_ne!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.count_events(BABY, 0, is_connected), 0);
}

// spec: link-supervision/no-place-no-audio-failure-guard
#[test]
fn a_tombstone_never_hears_the_baby_unit() {
    let w = tombstone_world();
    assert!(data_of(&w, BABY, "device_status") == 0);
    assert!(data_of(&w, BABY, "noise_alert") == 0);
    assert_eq!(
        w.count_events(BABY, 0, |e| matches!(e, LinkEvent::ParentConnected { .. })),
        0
    );
}
