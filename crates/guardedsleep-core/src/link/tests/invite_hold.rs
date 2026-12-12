//! The pending link of an invite holds the joiner's pin while the inviter decides
//! (`parent-invites-parent`): the proof deadline waits, and the same device may reconnect.

use super::common::*;
use crate::link::invite::JoinNote;
use crate::link::proofs::ParentName;
use crate::link::*;
use crate::pairing::{PARENT_SECRET_LEN, ParentSecret};
use crate::protocol::Role;

fn secret(byte: u8) -> ParentSecret {
    ParentSecret {
        bytes: vec![byte; PARENT_SECRET_LEN],
    }
}

fn pending_baby() -> Link {
    let mut l = started(Role::Baby).0;
    l.hold_first_pin();
    l.verify_without_proof_for_test();
    l
}

/// The attempt of a silent peer dies of liveness anyway; the proof deadline is what must wait.
fn proof_missing(actions: &[LinkAction]) -> bool {
    actions.iter().any(|a| {
        matches!(
            a,
            LinkAction::Emit { event: LinkEvent::Failed { reason } } if reason == "parent_proof_missing"
        )
    })
}

// spec: parent-invite/invitee-waits-for-the-inviter
#[test]
fn a_held_pin_suspends_the_proof_deadline() {
    let mut l = pending_baby();
    l.hold_pin(&secret(9), &ParentName("Gran".into()), Some("4711".into()));
    l.keep_alive_for_test(60_000);
    let actions = l.handle(60_000, LinkInput::Tick);
    assert!(!proof_missing(&actions), "{actions:?}");
}

// spec: parent-invite/invitee-waits-for-the-inviter
#[test]
fn the_same_device_sending_its_pin_again_is_not_a_second_device() {
    let mut l = pending_baby();
    l.hold_pin(&secret(9), &ParentName("Gran".into()), Some("4711".into()));
    assert!(matches!(l.take_join_note(), Some(JoinNote::Joined { .. })));
    l.hold_pin(&secret(9), &ParentName("Gran".into()), Some("4711".into()));
    assert_eq!(l.take_join_note(), None);
}

// spec: parent-invite/two-devices-race
#[test]
fn another_secret_burns_the_invite() {
    let mut l = pending_baby();
    l.hold_pin(&secret(9), &ParentName("Gran".into()), Some("4711".into()));
    l.take_join_note();
    l.hold_pin(&secret(8), &ParentName("Eve".into()), Some("0001".into()));
    assert_eq!(l.take_join_note(), Some(JoinNote::Second));
}
