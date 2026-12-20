//! `one-quiet-rule`: a parent that holds the child state cannot leave a stale lease behind by
//! being removed or forgotten. Anna (0) holds a stay, Ben (1) is the manager and hears the end.
// aihealth: disable=primitive_obsession -- the helpers take a link number and a clock reading in ms, like the fake-clock tests they serve

use super::super::test_support::*;
use super::super::*;
use super::child_state::{T0, ended_with, seen, start};
use super::remote_gate::deliver;
use crate::protocol::{ChildStateReason, DataMessage, ManageOutcome};

/// Anna (not a manager) holds a stay from `T0`, Ben (manager) has seen it.
fn holding() -> BabyHub {
    let mut links = Vec::new();
    for (i, name) in ["Anna", "Ben"].into_iter().enumerate() {
        let mut c = link_config(u8::try_from(i).expect("small"));
        c.parent_name = name.into();
        c.manager = i == 1;
        links.push(c);
    }
    let mut hub = BabyHub::new(HubConfig { links }).expect("a valid hub");
    hub.handle(0, HubInput::Start { entropy: 7 });
    for i in [0, 1] {
        pin(&mut hub, id(i));
        trust(&mut hub, id(i));
    }
    tick(&mut hub, 1_000);
    deliver(&mut hub, id(0), T0, &start(1, "stay"));
    deliver(&mut hub, id(1), T0 + 100, &seen(1));
    hub
}

fn manager_removes_anna(hub: &mut BabyHub, now: u64) -> Vec<HubAction> {
    let place = hub.place_id(id(0)).expect("a place");
    member_mut(hub, id(1)).baby_message_for_test(DataMessage::ManageRemove { id: place });
    tick(hub, now)
}

fn outcome(actions: &[HubAction]) -> Option<ManageOutcome> {
    sent(actions, id(1)).into_iter().find_map(|m| match m {
        DataMessage::ManageResult { outcome, .. } => Some(outcome),
        _ => None,
    })
}

// spec: link-supervision/holder-s-connection-lost-while-staying-failure
#[test]
fn a_manager_cannot_remove_the_holder_while_it_is_down_but_not_yet_lost() {
    let mut hub = holding();
    lose(&mut hub, id(0));
    tick(&mut hub, T0 + 5_000);
    // Inside the 60 s link-down time of the lease (and the parent grace).
    let actions = manager_removes_anna(&mut hub, T0 + 40_000);
    assert_eq!(outcome(&actions), Some(ManageOutcome::OnlyBabyDevice));
    assert!(hub.holds_link(id(0)));
    assert!(!ended_with(&actions, 1, ChildStateReason::Lost));
    // The state then ends by itself, and only after that the place can go.
    let actions = tick(&mut hub, T0 + 5_000 + 60_000);
    assert!(
        ended_with(&actions, 1, ChildStateReason::Lost),
        "{actions:?}"
    );
    let actions = manager_removes_anna(&mut hub, T0 + 5_000 + PARENT_GRACE_MS + 1_000);
    assert_eq!(outcome(&actions), Some(ManageOutcome::Removed));
}

// spec: link-supervision/holder-s-connection-lost-while-staying-failure
#[test]
fn a_manager_cannot_remove_the_connected_holder() {
    let mut hub = holding();
    let actions = manager_removes_anna(&mut hub, T0 + 2_000);
    assert_eq!(outcome(&actions), Some(ManageOutcome::OnlyBabyDevice));
    assert!(hub.holds_link(id(0)));
}

// spec: link-supervision/holder-s-connection-lost-while-staying-failure
#[test]
fn forgetting_the_holder_on_the_baby_unit_ends_the_state_at_once() {
    let mut hub = holding();
    lose(&mut hub, id(0));
    tick(&mut hub, T0 + 2_000);
    let actions = hub.handle(T0 + 3_000, HubInput::ForgetLink { link: id(0) });
    assert!(
        ended_with(&actions, 1, ChildStateReason::Lost),
        "{actions:?}"
    );
}

// spec: link-supervision/holder-s-connection-lost-while-staying-failure
#[test]
fn forgetting_the_connected_holder_is_refused_and_keeps_the_state() {
    let mut hub = holding();
    let actions = hub.handle(T0 + 3_000, HubInput::ForgetLink { link: id(0) });
    assert!(hub.holds_link(id(0)));
    assert!(!ended_with(&actions, 1, ChildStateReason::Lost));
}
