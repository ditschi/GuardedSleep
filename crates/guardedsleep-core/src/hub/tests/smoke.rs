use super::super::test_support::*;
use super::super::*;

#[test]
fn a_trusted_parent_shows_as_connected() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    assert_eq!(state_of_link(&hub, id(0)), Some(HubLinkState::Connected));
    assert_eq!(hub.status().map(|s| s.connected), Some(1));
    lose(&mut hub, id(0));
    tick(&mut hub, 2_000);
    assert_eq!(state_of_link(&hub, id(0)), Some(HubLinkState::Recovering));
}
