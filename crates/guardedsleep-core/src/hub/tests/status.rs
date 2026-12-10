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

#[test]
fn a_hub_is_running_between_start_and_stop_only() {
    let mut hub = BabyHub::new(HubConfig {
        links: vec![link_config(0)],
    })
    .expect("a valid hub");
    assert!(!hub.is_running());
    hub.handle(0, HubInput::Start { entropy: 1 });
    assert!(hub.is_running());
    hub.handle(1_000, HubInput::Stop);
    assert!(!hub.is_running());
}

#[test]
fn the_resume_bits_set_before_a_start_put_that_link_back_in_its_grace_period() {
    let mut hub = BabyHub::new(HubConfig {
        links: vec![link_config(0), link_config(1)],
    })
    .expect("a valid hub");
    hub.set_resume(&[
        LinkResume {
            in_grace: true,
            trusted_in_session: true,
        },
        LinkResume::default(),
    ]);
    hub.handle(0, HubInput::Start { entropy: 1 });
    let bits = hub.grace.resume_bits();
    assert!(bits[0].in_grace && bits[0].trusted_in_session);
    assert!(!bits[1].trusted_in_session);
}

#[test]
fn each_link_has_its_own_room_id_and_a_forgotten_one_has_none() {
    let mut hub = started_hub(2);
    let a = hub.room_id(id(0)).map(str::to_owned);
    let b = hub.room_id(id(1)).map(str::to_owned);
    assert!(a.as_deref().is_some_and(|r| !r.is_empty()));
    assert!(b.is_some());
    assert_ne!(a, b);
    assert_eq!(hub.room_id(id(5)), None);
    let mut out = Vec::new();
    hub.forget_link(id(1), 1_000, &mut out);
    assert_eq!(hub.room_id(id(1)), None);
}
