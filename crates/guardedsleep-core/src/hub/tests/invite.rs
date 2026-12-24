//! `parent-invites-parent` slices 1 to 3: a trusted manager invites a parent device. The hub
//! decides; the platform builds the pairing and persists the pin that `ParentPinned` names.

use super::super::invite::{INVITE_BUILD_MS, INVITE_CONFIRM_MS, INVITE_WINDOW_MS};
use super::super::test_support::{events, id, link_config, of_link, sent, tick};
use super::super::*;
use crate::protocol::{InviteRefusal, InviteText, parse_data_message};

/// A device that waits for an add hears no status, no alert and gets no microphone or probe.
pub(super) fn assert_no_sound_path(seen: &[HubAction], link: LinkId) {
    for action in of_link(seen, link) {
        match action {
            LinkAction::SetMicEnabled { .. } | LinkAction::ProbeTone { .. } => {
                panic!("a sound path to the waiting device: {action:?}")
            }
            LinkAction::SendData { text, .. } => assert!(
                !matches!(
                    parse_data_message(text),
                    Some(DataMessage::DeviceStatus(_) | DataMessage::NoiseAlert { .. })
                ),
                "{text}"
            ),
            _ => {}
        }
    }
}

/// The change counter in the last status a parent device was sent.
pub(super) fn last_manage_changes(actions: &[HubAction], link: LinkId) -> Option<u8> {
    sent(actions, link)
        .into_iter()
        .rev()
        .find_map(|m| match m {
            DataMessage::DeviceStatus(s) => Some(s),
            _ => None,
        })
        .and_then(|s| s.manage_changes)
}

pub(super) fn hub_of(n: u8) -> BabyHub {
    let links = (0..n)
        .map(|i| {
            let mut c = link_config(i);
            c.manager = i == 0;
            c
        })
        .collect();
    let mut hub = BabyHub::new(HubConfig { links }).expect("a valid hub");
    hub.handle(0, HubInput::Start { entropy: 7 });
    super::super::test_support::trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    hub
}

/// An invite that Dad's phone joined and the manager declined at 4 s.
pub(super) fn declined_invite() -> BabyHub {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, DADS_PHONE);
    tick(&mut hub, 3_000);
    ask(
        &mut hub,
        DataMessage::InviteConfirm { accept: false },
        4_000,
    );
    hub
}

pub(super) fn ask(hub: &mut BabyHub, msg: DataMessage, now: u64) -> Vec<HubAction> {
    hub.links[0]
        .as_mut()
        .expect("a member")
        .baby_message_for_test(msg);
    tick(hub, now)
}

pub(super) fn open(hub: &mut BabyHub, now: u64) -> Vec<HubAction> {
    let needed = ask(hub, DataMessage::InviteRequest, now);
    assert!(events(&needed).contains(&&HubEvent::InviteNeeded {
        by: Inviter::Parent(id(0))
    }));
    hub.handle(
        now,
        HubInput::OpenInvite {
            by: Inviter::Parent(id(0)),
            config: link_config(40),
            invite: InviteText("gsinvite".into()),
        },
    )
}

pub(super) fn refusal(actions: &[HubAction]) -> Option<InviteRefusal> {
    sent(actions, id(0)).into_iter().find_map(|m| match m {
        DataMessage::InviteRefused { reason } => Some(reason),
        _ => None,
    })
}

/// What a joining device sends in its pin (the secret is `byte` repeated).
#[derive(Clone, Copy)]
pub(super) struct Pin {
    pub(super) name: &'static str,
    pub(super) check: Option<&'static str>,
    pub(super) byte: u8,
}

pub(super) const DADS_PHONE: Pin = Pin {
    name: "Dad's phone",
    check: Some("4711"),
    byte: 9,
};
pub(super) const STRANGER: Pin = Pin {
    name: "Stranger",
    check: Some("0001"),
    byte: 9,
};
const FIRST: Pin = Pin {
    name: "First",
    check: Some("1111"),
    byte: 9,
};
const SECOND: Pin = Pin {
    name: "Second",
    check: Some("2222"),
    byte: 8,
};
const NO_NAME: Pin = Pin {
    name: "  ",
    check: Some("4711"),
    byte: 9,
};
const NO_CHECK: Pin = Pin {
    name: "Dad's phone",
    check: None,
    byte: 9,
};
const DAD: Pin = Pin {
    name: "Dad",
    check: Some("1234"),
    byte: 9,
};

/// A device proved the pending invite and sent its pin.
pub(super) fn join(hub: &mut BabyHub, pin: Pin) {
    let secret = crate::pairing::ParentSecret {
        bytes: vec![pin.byte; crate::pairing::PARENT_SECRET_LEN],
    };
    hub.join_pending_for_test(
        &crate::link::ParentName(pin.name.to_owned()),
        pin.check.map(|c| crate::link::CheckCode(c.to_owned())),
        &secret,
    );
}

pub(super) fn ended(actions: &[HubAction]) -> Option<bool> {
    events(actions).into_iter().find_map(|e| match e {
        HubEvent::InviteEnded { added, .. } => Some(*added),
        _ => None,
    })
}

// spec: parent-invite/mum-invites-from-her-own-phone
#[test]
fn a_manager_opens_an_invite_and_gets_the_text() {
    let mut hub = hub_of(1);
    let actions = open(&mut hub, 2_000);
    assert!(sent(&actions, id(0)).contains(&DataMessage::InviteOffer {
        invite: InviteText("gsinvite".into())
    }));
    assert_eq!(hub.pending_invite(), Some(id(1)));
    assert_eq!(hub.link_count(), 1, "the pending link is not a saved one");
}

// spec: parent-invite/mum-adds-grandma-s-tablet
// spec: pairing/pin-waits-in-memory
#[test]
fn the_added_device_is_pinned_only_after_the_inviter_confirms() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, DADS_PHONE);
    let joined = tick(&mut hub, 3_000);
    assert!(sent(&joined, id(0)).contains(&DataMessage::InviteJoined {
        device_name: "Dad's phone".into(),
        check: "4711".into()
    }));
    assert!(
        !events(&joined)
            .iter()
            .any(|e| matches!(e, HubEvent::InviteEnded { .. })),
        "nothing is stored before the answer"
    );
    let done = ask(&mut hub, DataMessage::InviteConfirm { accept: true }, 4_000);
    assert_eq!(ended(&done), Some(true));
    assert_eq!(hub.link_count(), 2);
    assert!(hub.holds_link(id(1)));
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/add-after-the-pin-window-failure
#[test]
fn adding_after_the_pin_window_ended_stores_nothing() {
    let mut hub = hub_of(1);
    let needed = ask(&mut hub, DataMessage::InviteRequest, 2_000);
    assert!(events(&needed).contains(&&HubEvent::InviteNeeded {
        by: Inviter::Parent(id(0))
    }));
    let mut config = link_config(40);
    config.pin_window_until_s = Some(100);
    hub.handle(
        2_000,
        HubInput::OpenInvite {
            by: Inviter::Parent(id(0)),
            config,
            invite: InviteText("gsinvite".into()),
        },
    );
    let clock = |unix_s| HubInput::Shared {
        input: LinkInput::WallClock { unix_s },
    };
    hub.handle(2_100, clock(50));
    join(&mut hub, DADS_PHONE);
    tick(&mut hub, 3_000);
    // The inviter takes long: the window of the pin is over when "Add" arrives.
    hub.handle(60_000, clock(150));
    let done = ask(
        &mut hub,
        DataMessage::InviteConfirm { accept: true },
        60_100,
    );
    assert_eq!(ended(&done), Some(false), "no unpinned link is kept");
    assert_eq!(hub.link_count(), 1);
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/not-this-device
#[test]
fn refusing_the_device_stores_nothing() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, STRANGER);
    tick(&mut hub, 3_000);
    let done = ask(
        &mut hub,
        DataMessage::InviteConfirm { accept: false },
        4_000,
    );
    assert_eq!(ended(&done), Some(false));
    assert_eq!(hub.link_count(), 1);
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/two-devices-race-attack
#[test]
fn a_second_device_burns_the_invite() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, FIRST);
    tick(&mut hub, 3_000);
    join(&mut hub, SECOND);
    let burned = tick(&mut hub, 3_500);
    assert_eq!(refusal(&burned), Some(InviteRefusal::Burned));
    assert_eq!(ended(&burned), Some(false));
    assert_eq!(hub.link_count(), 1);
}

// spec: parent-invite/no-answer-failure
// spec: link-supervision/invite-window-ends
#[test]
fn an_invite_nobody_answers_expires() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    let late = tick(&mut hub, 2_000 + INVITE_WINDOW_MS + 1);
    assert_eq!(refusal(&late), Some(InviteRefusal::Expired));
    assert_eq!(ended(&late), Some(false));
}

// spec: parent-invite/device-without-a-name-failure-guard
#[test]
fn a_device_without_a_name_is_refused() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, NO_NAME);
    let refused = tick(&mut hub, 3_000);
    assert_eq!(refusal(&refused), Some(InviteRefusal::Unnamed));
    assert_eq!(ended(&refused), Some(false));
    assert_eq!(hub.link_count(), 1);
}

// spec: parent-invite/device-without-a-check-code-failure-guard
// spec: pairing/older-joining-app-failure-guard
#[test]
fn a_device_without_a_check_code_is_refused_and_no_empty_code_is_relayed() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, NO_CHECK);
    let refused = tick(&mut hub, 3_000);
    assert_eq!(refusal(&refused), Some(InviteRefusal::Unsupported));
    assert_eq!(ended(&refused), Some(false));
    assert!(
        !sent(&refused, id(0))
            .iter()
            .any(|m| matches!(m, DataMessage::InviteJoined { .. }))
    );
}

// spec: parent-invite/no-answer-failure
#[test]
fn a_joined_device_waits_two_minutes_for_the_answer() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, DAD);
    tick(&mut hub, 3_000);
    let late = tick(&mut hub, 3_000 + INVITE_CONFIRM_MS + 1);
    assert_eq!(refusal(&late), Some(InviteRefusal::Expired));
    assert_eq!(hub.link_count(), 1);
}

// spec: parent-invite/invite-already-open
#[test]
fn a_second_request_while_one_is_open_is_busy() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    let again = ask(&mut hub, DataMessage::InviteRequest, 2_500);
    assert_eq!(refusal(&again), Some(InviteRefusal::Busy));
}

// spec: parent-invite/ten-parent-devices-saved
#[test]
fn a_full_list_refuses_the_invite() {
    let mut hub = hub_of(10);
    let actions = ask(&mut hub, DataMessage::InviteRequest, 2_000);
    assert_eq!(refusal(&actions), Some(InviteRefusal::Full));
}

// spec: parent-invite/waiting-device-hears-nothing-failure-guard
// spec: link-supervision/pending-link-is-silent-failure-guard
#[test]
fn the_pending_link_gets_no_audio_status_or_microphone() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    let actions = hub.handle(2_500, HubInput::AudioLevel { rms: 0.9 });
    assert!(
        of_link(&actions, id(1)).is_empty(),
        "nothing reaches the pending link: {actions:?}"
    );
}

// spec: parent-invite/mum-invites-from-her-own-phone
#[test]
fn the_invite_text_never_shows_in_debug_output() {
    let mut hub = hub_of(1);
    let actions = open(&mut hub, 2_000);
    assert!(!format!("{actions:?}").contains("gsinvite"));
}

// spec: parent-invite/not-a-manager
#[test]
fn a_device_that_may_not_manage_gets_no_answer() {
    let mut hub = hub_of(2);
    hub.links[1]
        .as_mut()
        .expect("a member")
        .baby_message_for_test(DataMessage::InviteRequest);
    super::super::test_support::trust(&mut hub, id(1));
    let actions = tick(&mut hub, 2_000);
    assert!(!sent(&actions, id(1)).iter().any(|m| matches!(
        m,
        DataMessage::InviteRefused { .. } | DataMessage::InviteOffer { .. }
    )));
    assert!(!events(&actions).contains(&&HubEvent::InviteNeeded {
        by: Inviter::Parent(id(1))
    }));
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/dad-sees-it
#[test]
fn only_an_added_device_counts_as_a_change_for_the_other_parents() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    assert_eq!(
        hub.manage_changes, 0,
        "asking for an invite changes nothing"
    );
    join(&mut hub, DADS_PHONE);
    tick(&mut hub, 3_000);
    assert_eq!(hub.manage_changes, 0, "a waiting device is no change");
    let done = ask(&mut hub, DataMessage::InviteConfirm { accept: true }, 4_000);
    assert_eq!(hub.manage_changes, 1);
    let later = tick(&mut hub, 5_000);
    assert_eq!(last_manage_changes(&[done, later].concat(), id(0)), Some(1));
}

// spec: parent-invite/dad-sees-it
#[test]
fn a_refused_or_cancelled_invite_is_no_change() {
    let hub = declined_invite();
    assert_eq!(hub.manage_changes, 0);
}

// spec: parent-invite/request-from-a-device-without-the-parent-secret-attack
#[test]
fn a_request_over_a_link_that_never_proved_the_parent_secret_is_ignored() {
    let links = vec![{
        let mut c = link_config(0);
        c.manager = true;
        c
    }];
    let mut hub = BabyHub::new(HubConfig { links }).expect("a valid hub");
    hub.handle(0, HubInput::Start { entropy: 7 });
    // No `trust`: the peer holds the PSK but has not proved the parent secret.
    hub.links[0]
        .as_mut()
        .expect("a member")
        .baby_message_for_test(DataMessage::InviteRequest);
    let actions = tick(&mut hub, 2_000);
    assert!(!events(&actions).contains(&&HubEvent::InviteNeeded {
        by: Inviter::Parent(id(0))
    }));
    assert!(sent(&actions, id(0)).is_empty(), "no answer: {actions:?}");
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/invite-already-open
#[test]
fn a_platform_that_never_builds_the_invite_does_not_block_the_next_request() {
    let mut hub = hub_of(1);
    let first = ask(&mut hub, DataMessage::InviteRequest, 2_000);
    assert!(events(&first).contains(&&HubEvent::InviteNeeded {
        by: Inviter::Parent(id(0))
    }));
    tick(&mut hub, 2_000 + INVITE_BUILD_MS + 1);
    let again = ask(
        &mut hub,
        DataMessage::InviteRequest,
        3_000 + INVITE_BUILD_MS,
    );
    assert!(events(&again).contains(&&HubEvent::InviteNeeded {
        by: Inviter::Parent(id(0))
    }));
}

// spec: link-supervision/invite-window-ends
#[test]
fn a_device_that_joins_late_still_gets_the_whole_confirm_window() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    let late = 2_000 + INVITE_WINDOW_MS - 30_000;
    join(&mut hub, DADS_PHONE);
    tick(&mut hub, late);
    tick(&mut hub, late + INVITE_CONFIRM_MS - 1_000);
    assert!(
        hub.pending_invite().is_some(),
        "30 s of the code left, 2 min to answer"
    );
    tick(&mut hub, late + INVITE_CONFIRM_MS + 1_000);
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/not-a-manager
#[test]
fn an_inviter_that_loses_the_permission_ends_its_invite() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    hub.handle(
        2_500,
        HubInput::SetManager {
            link: id(0),
            manager: false,
        },
    );
    tick(&mut hub, 3_000);
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/waiting-device-hears-nothing-failure-guard
// spec: link-supervision/pending-link-is-silent-failure-guard
#[test]
fn a_joined_pending_link_still_gets_no_status_alert_or_microphone() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, DADS_PHONE);
    let mut seen = Vec::new();
    for step in 0..60u64 {
        let now = 3_000 + step * 1_000;
        seen.extend(hub.handle(now, HubInput::AudioLevel { rms: 0.9 }));
        seen.extend(tick(&mut hub, now));
    }
    assert_no_sound_path(&seen, id(1));
}
