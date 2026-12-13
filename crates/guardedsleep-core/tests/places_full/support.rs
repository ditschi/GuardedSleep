//! Helpers of the `places_full` tests; the tag and the pinned pairing are in `common::places`.

use crate::common::places::notice;
use crate::common::*;
use guardedsleep_core::link::LinkEvent;
use guardedsleep_core::protocol::Role;

pub use crate::common::places::{SECRET, cleared, waiting_parent};

/// The cause key a parent records when a baby that had a place for it earlier says "full".
/// RED-ASSUMPTION: the brief names no key; 4.2 may rename it, and the test constant follows.
pub const CAUSE_KEY: &str = "places_full";

/// A `places_full` the baby would send on the live attempt, tagged with `secret`.
pub fn honest(w: &World, secret: &[u8]) -> String {
    notice(w, "places_full", secret, None)
}

pub fn places_full_events(w: &World, n: usize) -> usize {
    w.count_events(n, 0, |e| matches!(e, LinkEvent::PlacesFull))
}

pub fn persisted(w: &World, n: usize) -> usize {
    let key = format!("persisted:{n}");
    w.order.iter().filter(|x| **x == key).count()
}

/// A waiting parent (see [`waiting_parent`]) that receives the baby's honest `places_full`.
/// `resumed` is a parent whose platform resumed it from a run that had connected (mum),
/// otherwise a new one (grandma).
pub fn told_places_full(resumed: bool) -> World {
    let mut w = waiting_parent(resumed);
    let text = honest(&w, &SECRET);
    w.inject_data(PARENT, &text);
    w
}

/// A first pairing in which the baby never acknowledges the pin, run until the parent holds the
/// secret it generated. Returns the world and that secret.
pub fn unacknowledged_first_pin() -> (World, Vec<u8>) {
    let mut w = World::empty();
    w.add_node(cfg(Role::Baby, &PSK_A));
    w.add_node(cfg(Role::Parent, &PSK_A));
    w.nodes[BABY].drop_pin_ack = true;
    w.start(BABY, 1);
    w.start(PARENT, 2);
    for _ in 0..200 {
        if pinned_secret(&w).is_some() {
            break;
        }
        w.advance_by(50, 50);
    }
    let secret = pinned_secret(&w).unwrap_or_default();
    (w, secret)
}

pub fn pinned_secret(w: &World) -> Option<Vec<u8>> {
    w.nodes[PARENT].events.iter().find_map(|e| match e {
        LinkEvent::ParentPinned { secret, .. } => Some(secret.bytes.clone()),
        _ => None,
    })
}

/// The baby's `places_full` reaches a parent that is still waiting for the pin acknowledgement.
pub fn refused_first_pin() -> (World, Vec<u8>) {
    let (mut w, secret) = unacknowledged_first_pin();
    let text = honest(&w, &secret);
    w.inject_data(PARENT, &text);
    (w, secret)
}
