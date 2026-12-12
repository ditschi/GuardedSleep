//! The pending link of an invite holds the joiner's pin while the inviter decides
//! (`parent-invites-parent`): the proof deadline waits, and the same device may reconnect.

use super::common::*;
use crate::link::invite::{CheckCode, JoinNote};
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
    l.hold_pin(
        &secret(9),
        &ParentName("Gran".into()),
        Some(CheckCode("4711".into())),
    );
    l.keep_alive_for_test(60_000);
    let actions = l.handle(60_000, LinkInput::Tick);
    assert!(!proof_missing(&actions), "{actions:?}");
}

// spec: parent-invite/invitee-waits-for-the-inviter
#[test]
fn the_same_device_sending_its_pin_again_is_not_a_second_device() {
    let mut l = pending_baby();
    l.hold_pin(
        &secret(9),
        &ParentName("Gran".into()),
        Some(CheckCode("4711".into())),
    );
    assert!(matches!(l.take_join_note(), Some(JoinNote::Joined { .. })));
    l.hold_pin(
        &secret(9),
        &ParentName("Gran".into()),
        Some(CheckCode("4711".into())),
    );
    assert_eq!(l.take_join_note(), None);
}

// spec: parent-invite/two-devices-race-attack
#[test]
fn another_secret_burns_the_invite() {
    let mut l = pending_baby();
    l.hold_pin(
        &secret(9),
        &ParentName("Gran".into()),
        Some(CheckCode("4711".into())),
    );
    l.take_join_note();
    l.hold_pin(
        &secret(8),
        &ParentName("Eve".into()),
        Some(CheckCode("0001".into())),
    );
    assert_eq!(l.take_join_note(), Some(JoinNote::Second));
}

fn sent_texts(actions: &[LinkAction]) -> Vec<String> {
    actions
        .iter()
        .filter_map(|a| match a {
            LinkAction::SendData { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

// spec: parent-invite/not-this-device
#[test]
fn declining_tells_the_joiner_and_forgets_its_pin() {
    let mut l = pending_baby();
    l.hold_pin(
        &secret(9),
        &ParentName("Gran".into()),
        Some(CheckCode("4711".into())),
    );
    let actions = l.decline_joiner();
    let texts = sent_texts(&actions);
    assert_eq!(texts.len(), 1, "{actions:?}");
    assert_eq!(
        crate::protocol::parse_data_message(&texts[0]),
        Some(crate::protocol::DataMessage::InviteDeclined)
    );
    assert!(l.confirm_held_pin().is_empty());
}

// spec: parent-invite/not-this-device
#[test]
fn the_joining_parent_hears_that_the_invite_was_not_accepted() {
    let mut l = started(Role::Parent).0;
    let mut out = Vec::new();
    l.on_invite_message(crate::protocol::DataMessage::InviteDeclined, &mut out);
    assert!(events(out).contains(&LinkEvent::InviteDeclined));
}

// spec: parent-invite/not-this-device
#[test]
fn the_answer_reaches_a_joiner_that_still_waits_for_the_proof() {
    let mut l = started(Role::Parent).0;
    l.trust.proof_due = Some(1_000);
    let mut out = Vec::new();
    l.on_peer_message(crate::protocol::DataMessage::InviteDeclined, &mut out);
    assert!(events(out).contains(&LinkEvent::InviteDeclined));
}

#[test]
fn a_baby_ignores_the_not_accepted_answer() {
    let mut l = started(Role::Baby).0;
    l.trust.proof_due = Some(1_000);
    let mut out = Vec::new();
    l.on_peer_message(crate::protocol::DataMessage::InviteDeclined, &mut out);
    assert!(!events(out).contains(&LinkEvent::InviteDeclined));
}

fn shown_check_codes(actions: &[LinkAction]) -> Vec<String> {
    actions
        .iter()
        .filter_map(|a| match a {
            LinkAction::Emit {
                event: LinkEvent::CheckCode { code },
            } => Some(code.clone()),
            _ => None,
        })
        .collect()
}

// spec: parent-invite/check-code-at-scan-time
#[test]
fn a_parent_shows_its_check_code_from_the_scan_on() {
    let (_, start) = started(Role::Parent);
    let codes = shown_check_codes(&start);
    assert_eq!(codes.len(), 1, "{start:?}");
    assert_eq!(codes[0].len(), 4, "{codes:?}");
    assert!(codes[0].chars().all(|c| c.is_ascii_digit()));
}

// spec: parent-invite/check-code-at-scan-time
#[test]
fn a_baby_shows_no_check_code_at_the_start() {
    let (_, start) = started(Role::Baby);
    assert!(shown_check_codes(&start).is_empty());
}

// spec: parent-invite/request-from-a-device-without-the-parent-secret-attack
#[test]
fn a_baby_unit_drops_the_answers_that_only_a_parent_may_get() {
    let mut l = started(Role::Baby).0;
    let mut out = Vec::new();
    for msg in [
        crate::protocol::DataMessage::InviteDeclined,
        crate::protocol::DataMessage::InviteOffer {
            invite: crate::protocol::InviteText("x".into()),
        },
        crate::protocol::DataMessage::InviteJoined {
            device_name: "n".into(),
            check: "1234".into(),
        },
    ] {
        l.on_invite_message(msg, &mut out);
    }
    assert!(events(out).is_empty());
}
