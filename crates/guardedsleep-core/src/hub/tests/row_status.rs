//! The one status per saved parent device that the baby unit's list shows
//! (`baby-parent-devices-list` design D2): connected, places full, allowed, released, then the
//! link's own state.

use super::super::grace::{PARENT_GRACE_MS, REJOIN_WINDOW_MS};
use super::super::test_support::*;
use super::super::*;

#[test]
fn a_third_device_beside_two_connected_ones_shows_places_full() {
    let mut hub = started_hub(3);
    trust(&mut hub, id(0));
    trust(&mut hub, id(1));
    tick(&mut hub, 1_000);
    assert_eq!(state_of_link(&hub, id(0)), Some(HubLinkState::Connected));
    assert_eq!(state_of_link(&hub, id(1)), Some(HubLinkState::Connected));
    assert_eq!(state_of_link(&hub, id(2)), Some(HubLinkState::PlacesFull));
    tick(&mut hub, 1_000 + JOIN_WINDOW_MS + 1);
    assert_eq!(state_of_link(&hub, id(2)), Some(HubLinkState::PlacesFull));
}

#[test]
fn places_full_clears_when_a_grace_period_ends() {
    let mut hub = started_hub(3);
    trust(&mut hub, id(0));
    trust(&mut hub, id(1));
    tick(&mut hub, 1_000);
    lose(&mut hub, id(1));
    tick(&mut hub, 2_000);
    assert_eq!(state_of_link(&hub, id(1)), Some(HubLinkState::Recovering));
    assert_eq!(state_of_link(&hub, id(2)), Some(HubLinkState::PlacesFull));
    tick(&mut hub, 2_000 + PARENT_GRACE_MS + 1);
    assert_eq!(state_of_link(&hub, id(1)), Some(HubLinkState::Released));
    assert_ne!(state_of_link(&hub, id(2)), Some(HubLinkState::PlacesFull));
}

#[test]
fn reopen_join_shows_allowed_until_the_window_ends_and_a_probe_is_not_allowed() {
    let mut hub = hub_with_b_released();
    let since = 1_000 + JOIN_WINDOW_MS;
    // The release opens a probe at once; it is not an allowed window.
    assert_eq!(state_of_link(&hub, id(1)), Some(HubLinkState::Released));
    tick(&mut hub, since + 30_000);
    assert_eq!(state_of_link(&hub, id(1)), Some(HubLinkState::Released));
    let at = since + 600_000;
    hub.handle(at, HubInput::ReopenJoin);
    assert_eq!(state_of_link(&hub, id(1)), Some(HubLinkState::Allowed));
    tick(&mut hub, at + REJOIN_WINDOW_MS - 1);
    assert_eq!(state_of_link(&hub, id(1)), Some(HubLinkState::Allowed));
    tick(&mut hub, at + REJOIN_WINDOW_MS);
    assert_eq!(state_of_link(&hub, id(1)), Some(HubLinkState::Released));
}

#[test]
fn the_last_parent_is_never_released_and_stays_recovering() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    lose(&mut hub, id(0));
    tick(&mut hub, 2_000);
    tick(&mut hub, 2_000 + 4 * PARENT_GRACE_MS);
    assert_eq!(state_of_link(&hub, id(0)), Some(HubLinkState::Recovering));
}

#[test]
fn a_released_link_keeps_its_row_while_no_parent_is_trusted() {
    let mut hub = hub_with_b_released();
    lose(&mut hub, id(0));
    tick(&mut hub, 10 * 60_000);
    tick(&mut hub, 40 * 60_000);
    assert_eq!(state_of_link(&hub, id(0)), Some(HubLinkState::Recovering));
    assert_eq!(state_of_link(&hub, id(1)), Some(HubLinkState::Released));
}

#[test]
fn a_pinned_link_that_met_a_device_without_its_pin_shows_needs_pairing_again() {
    let mut hub = started_hub(2);
    pin(&mut hub, id(1));
    unknown_parent(&mut hub, id(1));
    tick(&mut hub, 1_000);
    assert_eq!(
        state_of_link(&hub, id(1)),
        Some(HubLinkState::NeedsPairAgain)
    );
}

#[test]
fn a_connected_proven_link_stays_connected_when_a_stranger_knocks() {
    let mut hub = started_hub(2);
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    unknown_parent(&mut hub, id(0));
    tick(&mut hub, 2_000);
    assert_eq!(state_of_link(&hub, id(0)), Some(HubLinkState::Connected));
}
