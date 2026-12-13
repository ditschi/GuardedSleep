//! `parent-invites-parent`: the edges of the hub's invite rules (limits, refusals, what reaches
//! the platform, the linger of a declined invite). The flows themselves are in `invite.rs`.

use super::super::invite::{
    INVITE_BUILD_MS, INVITE_CONFIRM_MS, INVITE_DECLINE_LINGER_MS, INVITE_WINDOW_MS,
};
use super::super::test_support::{id, link_config, lose, of_link, tick};
use super::super::*;
use super::invite::{DADS_PHONE, ask, ended, hub_of, join, open, refusal, sent};
use crate::invite::MAX_INVITE_BYTES;
use crate::protocol::{InviteRefusal, InviteText};

#[test]
fn the_invite_limits_are_the_decided_ones() {
    assert_eq!(INVITE_WINDOW_MS, 300_000);
    assert_eq!(INVITE_CONFIRM_MS, 120_000);
    assert_eq!(INVITE_BUILD_MS, 10_000);
    assert_eq!(INVITE_DECLINE_LINGER_MS, 20_000);
}

/// The platform answers `InviteNeeded` with this config and invite text.
fn open_with(hub: &mut BabyHub, config: LinkConfig, invite: String) -> Vec<HubAction> {
    ask(hub, DataMessage::InviteRequest, 2_000);
    hub.handle(
        2_000,
        HubInput::OpenInvite {
            by: id(0),
            config,
            invite: InviteText(invite),
        },
    )
}

// spec: parent-invite/mum-invites-from-her-own-phone
#[test]
fn an_invite_the_platform_built_empty_or_too_long_is_refused() {
    for invite in [String::new(), "x".repeat(MAX_INVITE_BYTES + 1)] {
        let mut hub = hub_of(1);
        let actions = open_with(&mut hub, link_config(40), invite);
        assert_eq!(refusal(&actions), Some(InviteRefusal::Unavailable));
        assert_eq!(hub.pending_invite(), None);
    }
    let mut hub = hub_of(1);
    let actions = open_with(&mut hub, link_config(40), "x".repeat(MAX_INVITE_BYTES));
    assert_eq!(refusal(&actions), None, "the longest invite still fits");
    assert!(hub.pending_invite().is_some());
}

// spec: parent-invite/not-a-manager
#[test]
fn an_invite_for_an_inviter_that_went_away_meanwhile_is_refused() {
    let mut hub = hub_of(1);
    ask(&mut hub, DataMessage::InviteRequest, 2_000);
    lose(&mut hub, id(0));
    let actions = hub.handle(
        2_100,
        HubInput::OpenInvite {
            by: id(0),
            config: link_config(40),
            invite: InviteText("gsinvite".into()),
        },
    );
    assert_eq!(hub.pending_invite(), None);
    assert!(
        !sent(&actions, id(0))
            .iter()
            .any(|m| matches!(m, DataMessage::InviteOffer { .. })),
        "nobody gets an offer"
    );
}

// spec: parent-invite/not-a-manager
#[test]
fn a_pending_link_config_that_could_manage_or_is_no_baby_link_is_refused() {
    let mut manager = link_config(40);
    manager.manager = true;
    let mut parent = link_config(40);
    parent.role = Role::Parent;
    for config in [manager, parent] {
        let mut hub = hub_of(1);
        let actions = open_with(&mut hub, config, "gsinvite".into());
        assert_eq!(refusal(&actions), Some(InviteRefusal::Unavailable));
        assert_eq!(hub.pending_invite(), None);
    }
}

// spec: link-supervision/pending-link-is-silent-failure-guard
#[test]
fn the_pending_link_starts_and_its_actions_reach_the_platform() {
    let mut hub = hub_of(1);
    let actions = open(&mut hub, 2_000);
    assert!(
        of_link(&actions, id(1))
            .iter()
            .any(|a| matches!(a, LinkAction::OpenMailbox { .. })),
        "the pending link opens its mailbox: {actions:?}"
    );
}

// spec: link-supervision/pending-link-is-silent-failure-guard
#[test]
fn the_pending_link_starts_like_a_hub_member_with_a_held_pin() {
    let mut hub = hub_of(1);
    let actions = open(&mut hub, 2_000);
    let mut expected = Link::new(link_config(40)).expect("a link");
    expected.join_hub(hub_nonce(hub.entropy));
    expected.defer_gate_to_hub();
    expected.hold_first_pin();
    let seed = hub.entropy ^ 1u64.wrapping_mul(0xA24B_AED4_963E_E407);
    let want: Vec<String> = expected
        .handle(2_000, LinkInput::Start { entropy: seed })
        .iter()
        .filter(|a| {
            !matches!(
                a,
                LinkAction::SetMicEnabled { .. } | LinkAction::ProbeTone { .. }
            )
        })
        .map(|a| format!("{a:?}"))
        .collect();
    let got: Vec<String> = of_link(&actions, id(1))
        .iter()
        .map(|a| format!("{a:?}"))
        .collect();
    assert!(!want.is_empty());
    assert_eq!(got, want);
}

// spec: link-supervision/pending-link-is-silent-failure-guard
#[test]
fn an_input_for_the_pending_link_is_driven_through_it() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    let mut out = Vec::new();
    hub.drive(id(1), 2_500, LinkInput::Stop, &mut out);
    assert!(!of_link(&out, id(1)).is_empty(), "{out:?}");
}

// spec: parent-invite/not-this-device
#[test]
fn an_answer_before_a_device_proved_the_invite_changes_nothing() {
    for accept in [true, false] {
        let mut hub = hub_of(1);
        open(&mut hub, 2_000);
        let actions = ask(&mut hub, DataMessage::InviteConfirm { accept }, 3_000);
        assert_eq!(ended(&actions), None, "accept={accept}");
        assert!(hub.pending_invite().is_some(), "accept={accept}");
        assert_eq!(hub.link_count(), 1);
    }
}

// spec: parent-invite/not-this-device
#[test]
fn a_declined_joiner_is_told_and_its_link_lingers_for_a_redial() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, DADS_PHONE);
    tick(&mut hub, 3_000);
    let done = ask(
        &mut hub,
        DataMessage::InviteConfirm { accept: false },
        4_000,
    );
    assert!(
        sent(&done, id(1)).contains(&DataMessage::InviteDeclined),
        "the joiner hears it: {done:?}"
    );
    assert!(hub.is_pending(id(1)), "the link lingers");
    assert_eq!(hub.pending_invite(), None, "but counts as no invite");
    tick(&mut hub, 4_000 + INVITE_DECLINE_LINGER_MS - 1);
    assert!(hub.is_pending(id(1)), "the linger lasts the whole time");
    let after = tick(&mut hub, 4_000 + INVITE_DECLINE_LINGER_MS);
    assert!(
        of_link(&after, id(1))
            .iter()
            .any(|a| matches!(a, LinkAction::CloseMailbox { .. })),
        "the link is released: {after:?}"
    );
    assert!(!hub.is_pending(id(1)));
}

// spec: parent-invite/not-this-device
#[test]
fn a_new_invite_ends_the_linger_of_a_declined_one() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, DADS_PHONE);
    tick(&mut hub, 3_000);
    ask(
        &mut hub,
        DataMessage::InviteConfirm { accept: false },
        4_000,
    );
    let again = open(&mut hub, 5_000);
    assert!(
        !of_link(&again, id(1)).is_empty(),
        "the old pending link is released: {again:?}"
    );
    assert_eq!(hub.pending_invite(), Some(id(2)));
}

// spec: parent-invite/no-answer-failure
#[test]
fn a_cancelled_invite_releases_its_pending_link() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    let done = ask(&mut hub, DataMessage::InviteCancel, 3_000);
    assert!(!of_link(&done, id(1)).is_empty(), "{done:?}");
    assert_eq!(ended(&done), Some(false));
}

// spec: link-supervision/invite-window-ends
#[test]
fn stopping_the_monitor_ends_an_open_invite() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    let stopped = hub.handle(3_000, HubInput::Stop);
    assert_eq!(ended(&stopped), Some(false));
    assert_eq!(hub.pending_invite(), None);
    assert!(!hub.is_pending(id(1)));
}

// spec: link-supervision/invite-window-ends
#[test]
fn an_invite_expires_exactly_when_its_window_is_over() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    tick(&mut hub, 2_000 + INVITE_WINDOW_MS - 1);
    assert!(hub.pending_invite().is_some());
    let late = tick(&mut hub, 2_000 + INVITE_WINDOW_MS);
    assert_eq!(refusal(&late), Some(InviteRefusal::Expired));
}
