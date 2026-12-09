use super::super::test_support::*;
use super::super::*;

#[test]
fn a_trusted_parent_shows_as_connected_and_a_lost_one_as_recovering() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    assert_eq!(state_of_link(&hub, id(0)), Some(HubLinkState::Connected));
    assert_eq!(hub.status().map(|s| s.connected), Some(1));
    lose(&mut hub, id(0));
    tick(&mut hub, 2_000);
    assert_eq!(state_of_link(&hub, id(0)), Some(HubLinkState::Recovering));
    assert_eq!(hub.status().map(|s| s.connected), Some(0));
}

#[test]
fn a_verified_attempt_whose_parent_is_not_proven_is_not_connected() {
    let mut hub = started_hub(2);
    verify_only(&mut hub, id(0));
    tick(&mut hub, 1_000);
    assert_eq!(state_of_link(&hub, id(0)), Some(HubLinkState::Waiting));
    assert_eq!(hub.status().map(|s| s.connected), Some(0));
}

#[test]
fn a_link_that_lost_its_parent_stays_in_its_grace_period_and_is_not_released_at_once() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    trust(&mut hub, id(1));
    tick(&mut hub, 1_000);
    lose(&mut hub, id(0));
    let actions = tick(&mut hub, 2_000);
    assert_eq!(released(&actions, id(0)), None);
    assert_eq!(state_of_link(&hub, id(0)), Some(HubLinkState::Recovering));
}

#[test]
fn the_other_parent_is_unknown_for_a_hub_of_one_pairing() {
    let hub = started_hub(1);
    assert_eq!(hub.other_parent, vec![Some(OtherParent::None)]);
}

#[test]
fn the_other_parent_is_absent_or_connected_by_the_trusted_link_of_the_other_pairing() {
    let mut hub = started_hub(2);
    assert_eq!(
        hub.other_parent,
        vec![Some(OtherParent::Absent), Some(OtherParent::Absent)]
    );
    trust(&mut hub, id(1));
    tick(&mut hub, 1_000);
    assert_eq!(
        hub.other_parent,
        vec![Some(OtherParent::Connected), Some(OtherParent::Absent)]
    );
}
