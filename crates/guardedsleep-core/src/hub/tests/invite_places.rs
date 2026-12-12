//! `parent-invites-parent` at the hub: how an added device sits beside the others (places, own
//! pairing and the inviter's comparison). The flow itself is in `invite.rs`.

use super::super::test_support::{id, trust};
use super::super::*;
use super::invite::{DADS_PHONE, Pin, ask, ended, hub_of, join, open, refusal, sent};
use crate::protocol::InviteRefusal;

/// A device that copied the name of grandma's tablet, but shows another code in the room.
const SPOOF: Pin = Pin {
    name: "Grandma's tablet",
    check: Some("9999"),
    byte: 9,
};

fn add(hub: &mut BabyHub, pin: Pin) {
    open(hub, 2_000);
    join(hub, pin);
    super::super::test_support::tick(hub, 3_000);
    ask(hub, DataMessage::InviteConfirm { accept: true }, 4_000);
}

// spec: link-supervision/hub-with-four-pairings
#[test]
fn the_pending_link_is_one_more_place_and_a_further_request_waits() {
    let mut hub = hub_of(9);
    open(&mut hub, 2_000);
    assert_eq!(hub.pending_invite(), Some(id(9)));
    let again = ask(&mut hub, DataMessage::InviteRequest, 2_500);
    assert_eq!(refusal(&again), Some(InviteRefusal::Busy));
    ask(&mut hub, DataMessage::InviteCancel, 3_000);
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/both-places-held
#[test]
fn an_invite_is_made_while_both_places_are_held() {
    let mut hub = hub_of(3);
    trust(&mut hub, id(1));
    let actions = open(&mut hub, 2_000);
    assert_eq!(refusal(&actions), None, "the invite is not refused");
    assert_eq!(hub.pending_invite(), Some(id(3)));
}

// spec: link-supervision/confirmed-device-and-places-full
#[test]
fn a_confirmed_device_keeps_its_pairing_when_the_places_are_full() {
    let mut hub = hub_of(2);
    trust(&mut hub, id(1));
    add(&mut hub, DADS_PHONE);
    assert!(hub.holds_link(id(2)), "the pairing is kept");
    assert!(
        hub.places_full_for(id(2), 5_000),
        "but it waits for a place"
    );
}

// spec: pairing/own-pairing-per-parent-device
#[test]
fn every_device_has_its_own_pairing_and_forgetting_one_leaves_the_rest() {
    let mut hub = hub_of(2);
    add(&mut hub, DADS_PHONE);
    assert_eq!(hub.link_count(), 3);
    let rooms: Vec<_> = (0..3)
        .map(|i| hub.room_id(id(i)).map(str::to_owned))
        .collect();
    assert!(rooms.iter().all(Option::is_some));
    assert!(rooms[0] != rooms[1] && rooms[1] != rooms[2] && rooms[0] != rooms[2]);
    hub.handle(9_000, HubInput::ForgetLink { link: id(1) });
    assert!(!hub.holds_link(id(1)), "one pairing is gone");
    assert!(hub.holds_link(id(0)), "the trusted one is untouched");
    assert!(hub.holds_link(id(2)), "the added device keeps its own");
}

// spec: parent-invite/name-spoof-attack
// spec: parent-invite/codes-differ
#[test]
fn the_inviter_sees_the_code_the_device_sent_and_can_refuse_it() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, SPOOF);
    let joined = super::super::test_support::tick(&mut hub, 3_000);
    assert!(sent(&joined, id(0)).contains(&DataMessage::InviteJoined {
        device_name: "Grandma's tablet".into(),
        check: "9999".into()
    }));
    let done = ask(
        &mut hub,
        DataMessage::InviteConfirm { accept: false },
        4_000,
    );
    assert_eq!(ended(&done), Some(false));
    assert_eq!(hub.link_count(), 1, "nothing is stored");
}
