//! `parent-invites-parent`: which invite and manage messages a link acts on by role, what a
//! manager's requests put on the wire, and the pin hold of a pending link end to end.

use super::common::*;
use crate::link::invite::JoinNote;
use crate::link::*;
use crate::pairing::{PARENT_SECRET_LEN, ParentSecret};
use crate::protocol::{
    DataMessage, InviteRefusal, InviteText, ManageOutcome, ManagedPlace, Role, parse_data_message,
};

fn trusted(role: Role) -> Link {
    let mut l = started(role).0;
    l.trust_for_test();
    l
}

fn deliver(l: &mut Link, msg: DataMessage) -> Vec<LinkEvent> {
    let mut out = Vec::new();
    l.on_peer_message(msg, &mut out);
    events(out)
}

fn proof_missing(actions: &[LinkAction], reason: &str) -> bool {
    actions.iter().any(|a| {
        matches!(
            a,
            LinkAction::Emit { event: LinkEvent::Failed { reason: r } } if r == reason
        )
    })
}

// spec: parent-invite/mum-invites-from-her-own-phone
#[test]
fn a_manager_request_goes_over_the_wire() {
    let cases = [
        (LinkInput::RequestInvite, DataMessage::InviteRequest),
        (LinkInput::CancelInvite, DataMessage::InviteCancel),
        (
            LinkInput::ConfirmInvite { accept: true },
            DataMessage::InviteConfirm { accept: true },
        ),
        (
            LinkInput::ConfirmInvite { accept: false },
            DataMessage::InviteConfirm { accept: false },
        ),
    ];
    for (input, want) in cases {
        let mut l = trusted(Role::Parent);
        let actions = l.handle(1_000, input);
        let sent: Vec<_> = actions
            .iter()
            .filter_map(|a| match a {
                LinkAction::SendData { text, .. } => parse_data_message(text),
                _ => None,
            })
            .collect();
        assert!(sent.contains(&want), "{want:?} in {sent:?}");
    }
}

// spec: parent-invite/mum-invites-from-her-own-phone
#[test]
fn the_parent_acts_on_what_the_baby_unit_answers() {
    let mut l = trusted(Role::Parent);
    let places = vec![ManagedPlace {
        id: 4,
        name: "Dad".into(),
        connected: true,
        manager: false,
        you: false,
        removable: false,
    }];
    assert!(
        deliver(
            &mut l,
            DataMessage::ManagePlaces {
                places: places.clone(),
                connected: 1
            }
        )
        .contains(&LinkEvent::ManagePlaces {
            places,
            connected: 1
        })
    );
    assert!(
        deliver(
            &mut l,
            DataMessage::ManageResult {
                id: 4,
                outcome: ManageOutcome::Removed
            }
        )
        .contains(&LinkEvent::ManageResult {
            id: 4,
            outcome: ManageOutcome::Removed
        })
    );
}

// spec: parent-invite/mum-invites-from-her-own-phone
#[test]
fn the_inviting_parent_acts_on_the_invite_answers() {
    let mut l = trusted(Role::Parent);
    let invite = InviteText("gsinvite".into());
    assert!(
        deliver(
            &mut l,
            DataMessage::InviteOffer {
                invite: invite.clone()
            }
        )
        .contains(&LinkEvent::InviteOffered { invite })
    );
    assert!(
        deliver(
            &mut l,
            DataMessage::InviteRefused {
                reason: InviteRefusal::Busy
            }
        )
        .contains(&LinkEvent::InviteRefused {
            reason: InviteRefusal::Busy
        })
    );
    assert!(
        deliver(
            &mut l,
            DataMessage::InviteJoined {
                device_name: "Gran".into(),
                check: "4711".into()
            }
        )
        .iter()
        .any(|e| matches!(e, LinkEvent::InviteJoined { check, .. } if check == "4711"))
    );
    assert!(deliver(&mut l, DataMessage::InviteDeclined).contains(&LinkEvent::InviteDeclined));
    assert!(
        deliver(&mut l, DataMessage::InviteDeclined).is_empty(),
        "a joiner reports it once"
    );
}

// spec: parent-invite/mum-invites-from-her-own-phone
#[test]
fn a_baby_unit_ignores_the_answers_meant_for_a_parent() {
    let mut l = trusted(Role::Baby);
    let none = [
        DataMessage::InviteOffer {
            invite: InviteText("gsinvite".into()),
        },
        DataMessage::InviteRefused {
            reason: InviteRefusal::Busy,
        },
        DataMessage::InviteJoined {
            device_name: "Gran".into(),
            check: "4711".into(),
        },
        DataMessage::InviteDeclined,
    ];
    for msg in none {
        assert!(deliver(&mut l, msg.clone()).is_empty(), "{msg:?}");
    }
}

#[test]
fn a_trusted_parents_reopen_join_reaches_the_hub_through_a_hub_member() {
    let mut l = trusted(Role::Baby);
    l.join_hub(1);
    deliver(&mut l, DataMessage::ReopenJoin);
    assert!(l.take_rejoin_request());
}

// spec: parent-invite/invitee-waits-for-the-inviter
#[test]
fn a_pin_arriving_at_a_pending_link_is_held_and_pinned_only_on_confirm() {
    let mut l = started(Role::Baby).0;
    l.hold_first_pin();
    l.verify_without_proof_for_test();
    let secret = ParentSecret {
        bytes: vec![9; PARENT_SECRET_LEN],
    };
    let mut out = Vec::new();
    l.on_peer_message(
        DataMessage::ParentPin {
            secret,
            name: "Gran".into(),
            check: Some("4711".into()),
        },
        &mut out,
    );
    assert!(
        !events(out)
            .iter()
            .any(|e| matches!(e, LinkEvent::ParentPinned { .. })),
        "nothing is pinned before the answer"
    );
    assert!(matches!(l.take_join_note(), Some(JoinNote::Joined { .. })));
    assert!(l.can_pin_held());
    let pinned = events(l.confirm_held_pin());
    assert!(
        pinned
            .iter()
            .any(|e| matches!(e, LinkEvent::ParentPinned { .. })),
        "{pinned:?}"
    );
    assert!(l.confirm_held_pin().is_empty(), "the pin is pinned once");
}

#[test]
fn a_baby_refuses_a_missing_proof_exactly_when_it_is_due() {
    let mut l = started(Role::Baby).0;
    l.verify_without_proof_for_test();
    l.trust.proof_due = Some(60_000);
    l.keep_alive_for_test(59_999);
    assert!(!proof_missing(
        &l.handle(59_999, LinkInput::Tick),
        "parent_proof_missing"
    ));
    l.keep_alive_for_test(60_000);
    assert!(proof_missing(
        &l.handle(60_000, LinkInput::Tick),
        "parent_proof_missing"
    ));
}

// spec: parent-invite/invitee-waits-for-the-inviter
#[test]
fn a_parent_without_an_invite_window_does_not_wait_for_an_acknowledgement_forever() {
    let mut l = started(Role::Parent).0;
    l.verify_without_proof_for_test();
    // The pin was sent but never acknowledged, and no invite window is known: that is no
    // invitation waiting for a person, so a missing proof is refused when due.
    l.trust.pin_unacked = true;
    l.trust.window_until = None;
    l.trust.proof_due = Some(60_000);
    l.keep_alive_for_test(60_000);
    let actions = l.handle(60_000, LinkInput::Tick);
    assert!(proof_missing(&actions, "baby_proof_missing"), "{actions:?}");
}
