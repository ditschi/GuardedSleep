//! `baby-unit-invite` slice 1: the unlocked baby unit opens an invite itself while it monitors.
//! The decisions are the hub's (`Inviter::BabyUnit`); the platform only builds the invite text,
//! forwards the alive sign and the answer, and shows the events.

use super::super::invite::{Inviter, LocalInviteEnd};
use super::super::test_support::{events, id, link_config, lose, of_link, sent, tick, trust};
use super::super::*;
use super::invite::{DADS_PHONE, Pin, ask, hub_of, join, open, refusal};
use crate::protocol::{InviteRefusal, InviteText};

pub(super) const GRANDMA: Pin = Pin {
    name: "Grandma's tablet",
    check: Some("4721"),
    byte: 9,
};

/// The baby unit asks for an invite and the platform answers with the invite text.
pub(super) fn open_local(hub: &mut BabyHub, now: u64) -> Vec<HubAction> {
    let needed = hub.handle(now, HubInput::RequestLocalInvite);
    assert!(
        events(&needed).contains(&&HubEvent::InviteNeeded {
            by: Inviter::BabyUnit
        }),
        "the hub asks the platform for an invite with the baby unit as inviter: {needed:?}"
    );
    hub.handle(
        now,
        HubInput::OpenInvite {
            by: Inviter::BabyUnit,
            config: link_config(40),
            invite: InviteText("gsinvite".into()),
        },
    )
}

pub(super) fn alive(hub: &mut BabyHub, now: u64) -> Vec<HubAction> {
    hub.handle(now, HubInput::LocalInviteAlive)
}

pub(super) fn answer(hub: &mut BabyHub, accept: Option<bool>, now: u64) -> Vec<HubAction> {
    hub.handle(now, HubInput::AnswerLocalInvite { accept })
}

pub(super) fn local_ended(actions: &[HubAction]) -> Option<LocalInviteEnd> {
    events(actions).into_iter().find_map(|e| match e {
        HubEvent::LocalInviteEnded { reason } => Some(*reason),
        _ => None,
    })
}

fn offered(actions: &[HubAction]) -> Option<String> {
    events(actions).into_iter().find_map(|e| match e {
        HubEvent::LocalInviteOffer { invite, .. } => Some(invite.0.clone()),
        _ => None,
    })
}

pub(super) fn joined(actions: &[HubAction]) -> Option<(String, String)> {
    events(actions).into_iter().find_map(|e| match e {
        HubEvent::LocalInviteJoined {
            device_name, check, ..
        } => Some((device_name.clone(), check.clone())),
        _ => None,
    })
}

// spec: parent-invite/grandma-is-added-at-the-cot
// spec: parent-invite/add
#[test]
fn the_baby_unit_opens_an_invite_and_adds_the_device_that_proved_it() {
    let mut hub = hub_of(1);
    let opened = open_local(&mut hub, 2_000);
    assert_eq!(offered(&opened).as_deref(), Some("gsinvite"));
    assert!(
        !sent(&opened, id(0))
            .iter()
            .any(|m| matches!(m, DataMessage::InviteOffer { .. })),
        "mum's phone is not the inviter and gets no offer"
    );
    assert_eq!(hub.pending_invite(), Some(id(1)));

    join(&mut hub, GRANDMA);
    alive(&mut hub, 3_000);
    let proven = tick(&mut hub, 3_000);
    assert_eq!(
        joined(&proven),
        Some(("Grandma's tablet".to_owned(), "4721".to_owned()))
    );
    assert_eq!(local_ended(&proven), None, "nothing is stored before Add");
    assert_eq!(hub.link_count(), 1);

    // The joiner gets no audio, alert or status while it waits.
    let loud = hub.handle(3_500, HubInput::AudioLevel { rms: 0.9 });
    assert!(of_link(&loud, id(1)).is_empty(), "{loud:?}");

    alive(&mut hub, 3_900);
    let done = answer(&mut hub, Some(true), 4_000);
    assert_eq!(local_ended(&done), Some(LocalInviteEnd::Added));
    assert_eq!(hub.link_count(), 2);
    assert!(hub.holds_link(id(1)), "the pairing is stored");
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/no-parent-device-is-connected
#[test]
fn with_no_parent_connected_the_invite_survives_and_can_be_confirmed() {
    let mut hub = hub_of(1);
    lose(&mut hub, id(0));
    open_local(&mut hub, 2_000);
    for step in 1..=12u64 {
        let now = 2_000 + step * 5_000;
        alive(&mut hub, now);
        tick(&mut hub, now);
    }
    assert!(!hub.is_open(id(0)), "no parent device is connected");
    assert_eq!(
        hub.pending_invite(),
        Some(id(1)),
        "the invite is still open"
    );

    join(&mut hub, GRANDMA);
    alive(&mut hub, 63_000);
    tick(&mut hub, 63_000);
    alive(&mut hub, 64_000);
    let done = answer(&mut hub, Some(true), 64_500);
    assert_eq!(local_ended(&done), Some(LocalInviteEnd::Added));
    assert!(hub.holds_link(id(1)));
}

// spec: parent-invite/both-places-held
#[test]
fn with_both_places_held_the_new_device_is_saved_and_waits() {
    let mut hub = hub_of(2);
    trust(&mut hub, id(1));
    tick(&mut hub, 1_500);
    open_local(&mut hub, 2_000);
    join(&mut hub, GRANDMA);
    alive(&mut hub, 3_000);
    tick(&mut hub, 3_000);
    alive(&mut hub, 3_900);
    let done = answer(&mut hub, Some(true), 4_000);
    assert_eq!(local_ended(&done), Some(LocalInviteEnd::Added));
    assert!(hub.holds_link(id(2)), "the new device is saved");
    assert!(hub.places_full_for(id(2), 5_000), "and waits for a place");
    assert!(
        hub.is_open(id(0)) && hub.is_open(id(1)),
        "nobody is dropped"
    );
}

// spec: parent-invite/ten-parent-devices-saved-failure
#[test]
fn ten_saved_parent_devices_give_no_invite() {
    let mut hub = hub_of(10);
    let actions = hub.handle(2_000, HubInput::RequestLocalInvite);
    assert_eq!(local_ended(&actions), Some(LocalInviteEnd::Full));
    assert!(
        !events(&actions).contains(&&HubEvent::InviteNeeded {
            by: Inviter::BabyUnit
        }),
        "no invite is asked for"
    );
    assert_eq!(hub.pending_invite(), None);
    assert_eq!(hub.link_count(), 10);
}

// spec: parent-invite/mum-s-invite-is-open-failure
#[test]
fn a_parents_open_invite_makes_the_baby_unit_busy_and_stays_untouched() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    let actions = hub.handle(2_500, HubInput::RequestLocalInvite);
    assert_eq!(local_ended(&actions), Some(LocalInviteEnd::Busy));
    assert!(!events(&actions).contains(&&HubEvent::InviteNeeded {
        by: Inviter::BabyUnit
    }));
    assert_eq!(hub.pending_invite(), Some(id(1)), "mum's code is untouched");

    join(&mut hub, DADS_PHONE);
    let proven = tick(&mut hub, 3_000);
    assert!(sent(&proven, id(0)).contains(&DataMessage::InviteJoined {
        device_name: "Dad's phone".into(),
        check: "4711".into()
    }));
}

// spec: parent-invite/the-baby-unit-s-invite-is-open-failure
#[test]
fn the_baby_units_open_invite_makes_a_parent_request_busy_and_stays_untouched() {
    let mut hub = hub_of(1);
    open_local(&mut hub, 2_000);
    let again = ask(&mut hub, DataMessage::InviteRequest, 2_500);
    assert_eq!(refusal(&again), Some(InviteRefusal::Busy));
    assert_eq!(hub.pending_invite(), Some(id(1)), "the code is untouched");

    join(&mut hub, GRANDMA);
    alive(&mut hub, 3_000);
    let proven = tick(&mut hub, 3_000);
    assert_eq!(
        joined(&proven),
        Some(("Grandma's tablet".to_owned(), "4721".to_owned()))
    );
}
