//! `baby-unit-invite` slices 2 and 3: only the baby unit answers its invite, and every end of
//! the invite (refusal, timeout, lock, silence, stop) stores nothing and tells the joiner.

use super::super::grace::REJOIN_WINDOW_MS;
use super::super::invite::{INVITE_ALIVE_MS, INVITE_CONFIRM_MS, INVITE_WINDOW_MS, LocalInviteEnd};
use super::super::test_support::{id, lose, of_link, sent, tick, trust};
use super::super::*;
use super::baby_unit_invite::{GRANDMA, alive, answer, joined, local_ended, open_local};
use super::invite::{DADS_PHONE, Pin, ask, hub_of, join, open};
use crate::link::LinkAction;
use crate::protocol::parse_data_message;

const NO_NAME: Pin = Pin {
    name: "  ",
    check: Some("4721"),
    byte: 9,
};
const OTHER: Pin = Pin {
    name: "Pixel 8",
    check: Some("8806"),
    byte: 8,
};

/// Alive signs every 5 s and a tick, from `from` (exclusive) to `to` (inclusive); returns what
/// the hub did. An invite that the core ends in between shows in the result.
fn watch(hub: &mut BabyHub, from: u64, to: u64) -> Vec<HubAction> {
    let mut seen = Vec::new();
    let mut now = from;
    while now < to {
        now = (now + 5_000).min(to);
        seen.extend(alive(hub, now));
        // The waiting device answers heartbeats like a real joiner; `tick` keeps only saved links.
        hub.keep_pending_alive_for_test(super::super::grace::At(now));
        seen.extend(tick(hub, now));
    }
    seen
}

/// A baby-unit invite that grandma's tablet proved at 3 s.
fn proven() -> BabyHub {
    let mut hub = hub_of(1);
    open_local(&mut hub, 2_000);
    join(&mut hub, GRANDMA);
    alive(&mut hub, 3_000);
    tick(&mut hub, 3_000);
    hub
}

// spec: parent-invite/a-parent-device-cannot-confirm-it-failure-guard
#[test]
fn a_parents_confirm_or_cancel_does_nothing_to_the_baby_units_invite() {
    let mut hub = proven();
    ask(&mut hub, DataMessage::InviteConfirm { accept: true }, 3_500);
    ask(&mut hub, DataMessage::InviteCancel, 3_600);
    assert_eq!(hub.link_count(), 1, "nothing is stored");
    assert!(hub.pending_invite().is_some(), "the invite is untouched");
    alive(&mut hub, 3_900);
    let done = answer(&mut hub, Some(true), 4_000);
    assert_eq!(local_ended(&done), Some(LocalInviteEnd::Added));
}

// spec: parent-invite/a-parent-device-cannot-confirm-it-failure-guard
#[test]
fn the_baby_units_answer_does_nothing_to_a_parents_invite() {
    let mut hub = hub_of(1);
    open(&mut hub, 2_000);
    join(&mut hub, DADS_PHONE);
    tick(&mut hub, 3_000);
    alive(&mut hub, 3_500);
    let ignored = [
        answer(&mut hub, Some(true), 4_000),
        answer(&mut hub, Some(false), 4_100),
        answer(&mut hub, None, 4_200),
    ]
    .concat();
    assert_eq!(local_ended(&ignored), None);
    assert_eq!(hub.link_count(), 1);
    assert!(hub.pending_invite().is_some(), "mum's invite is untouched");
}

// spec: parent-invite/a-stranger-scanned-a-photo-of-the-code-attack
#[test]
fn not_this_device_stores_nothing_and_tells_the_joiner() {
    let mut hub = proven();
    alive(&mut hub, 3_900);
    let done = answer(&mut hub, Some(false), 4_000);
    assert_eq!(local_ended(&done), Some(LocalInviteEnd::Declined));
    assert!(
        sent(&done, id(1)).contains(&DataMessage::InviteDeclined),
        "the joiner is told: {done:?}"
    );
    assert_eq!(hub.link_count(), 1);
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/two-devices-on-one-code-attack
#[test]
fn a_second_device_burns_the_baby_units_invite() {
    let mut hub = proven();
    join(&mut hub, OTHER);
    alive(&mut hub, 3_500);
    let burned = tick(&mut hub, 3_500);
    assert_eq!(local_ended(&burned), Some(LocalInviteEnd::Burned));
    assert_eq!(hub.link_count(), 1);
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/nameless-device-at-the-baby-unit-failure-guard
#[test]
fn a_device_without_a_name_is_refused_at_the_baby_unit() {
    let mut hub = hub_of(1);
    open_local(&mut hub, 2_000);
    join(&mut hub, NO_NAME);
    alive(&mut hub, 3_000);
    let refused = tick(&mut hub, 3_000);
    assert_eq!(local_ended(&refused), Some(LocalInviteEnd::Unnamed));
    assert_eq!(hub.link_count(), 1);
}

// spec: parent-invite/nobody-answers-failure
#[test]
fn an_unanswered_confirmation_ends_like_not_this_device() {
    let mut hub = proven();
    let seen = watch(&mut hub, 3_000, 3_000 + INVITE_CONFIRM_MS + 1_000);
    assert_eq!(local_ended(&seen), Some(LocalInviteEnd::Unanswered));
    assert!(
        sent(&seen, id(1)).contains(&DataMessage::InviteDeclined),
        "the tablet says \"Not accepted\": {seen:?}"
    );
    assert_eq!(hub.link_count(), 1);
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/device-waiting-for-the-baby-unit-hears-nothing-failure-guard
#[test]
fn the_device_waiting_for_the_baby_unit_hears_nothing() {
    let mut hub = proven();
    let mut seen = Vec::new();
    for step in 0..30u64 {
        let now = 3_500 + step * 1_000;
        seen.extend(hub.handle(now, HubInput::AudioLevel { rms: 0.9 }));
        alive(&mut hub, now);
        seen.extend(tick(&mut hub, now));
    }
    for action in of_link(&seen, id(1)) {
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

// spec: parent-invite/code-runs-out
#[test]
fn the_code_runs_out_after_five_minutes() {
    let mut hub = hub_of(1);
    open_local(&mut hub, 2_000);
    let early = watch(&mut hub, 2_000, 2_000 + INVITE_WINDOW_MS - 1_000);
    assert_eq!(local_ended(&early), None);
    let seen = watch(
        &mut hub,
        2_000 + INVITE_WINDOW_MS - 1_000,
        2_000 + INVITE_WINDOW_MS,
    );
    assert_eq!(local_ended(&seen), Some(LocalInviteEnd::Expired));
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/baby-unit-locked-while-the-code-shows-failure
#[test]
fn a_cancel_ends_the_invite_and_clears_the_pending_pin() {
    let mut hub = proven();
    let seen = answer(&mut hub, None, 3_500);
    assert_eq!(local_ended(&seen), Some(LocalInviteEnd::Cancelled));
    assert_eq!(hub.pending_invite(), None);
    assert_eq!(hub.link_count(), 1);
    let late = answer(&mut hub, Some(true), 3_600);
    assert_eq!(local_ended(&late), None, "nothing is left to add");
    assert_eq!(hub.link_count(), 1);
}

// spec: parent-invite/the-screen-stops-reporting-failure-guard
#[test]
fn fifteen_seconds_without_an_alive_sign_end_the_invite() {
    // 19:31:00 is 2_000; the last sign comes at 19:31:05, the screen then stops reporting.
    let mut hub = hub_of(1);
    open_local(&mut hub, 2_000);
    join(&mut hub, GRANDMA);
    tick(&mut hub, 4_000);
    alive(&mut hub, 7_000);
    let still = tick(&mut hub, 7_000 + INVITE_ALIVE_MS - 1);
    assert_eq!(local_ended(&still), None, "14.999 s are not yet 15 s");
    let ended = tick(&mut hub, 7_000 + INVITE_ALIVE_MS);
    assert_eq!(local_ended(&ended), Some(LocalInviteEnd::Cancelled));
    let late = answer(&mut hub, Some(true), 7_000 + INVITE_ALIVE_MS + 5_000);
    assert_eq!(local_ended(&late), None);
    assert_eq!(hub.link_count(), 1, "Add after the end stores nothing");
}

// spec: parent-invite/the-screen-stops-reporting-failure-guard
#[test]
fn add_with_a_stale_sign_stores_nothing_even_before_the_next_tick() {
    let mut hub = hub_of(1);
    open_local(&mut hub, 2_000);
    join(&mut hub, GRANDMA);
    tick(&mut hub, 4_000);
    alive(&mut hub, 7_000);
    let done = answer(&mut hub, Some(true), 7_000 + INVITE_ALIVE_MS + 1_000);
    assert_eq!(hub.link_count(), 1);
    assert!(!hub.holds_link(id(1)));
    assert_ne!(local_ended(&done), Some(LocalInviteEnd::Added));
    assert_eq!(hub.pending_invite(), None);
}

// spec: parent-invite/monitoring-stops-failure
#[test]
fn stopping_monitoring_ends_the_invite() {
    let mut hub = proven();
    let seen = hub.handle(4_000, HubInput::Stop);
    assert_eq!(local_ended(&seen), Some(LocalInviteEnd::Cancelled));
    assert_eq!(hub.pending_invite(), None);
    assert_eq!(hub.link_count(), 1);
    assert_eq!(joined(&seen), None);
}

// spec: parent-invite/a-parent-device-drops-while-the-code-shows
#[test]
fn a_parent_dropping_leaves_the_code_valid() {
    let mut hub = hub_of(1);
    open_local(&mut hub, 2_000);
    lose(&mut hub, id(0));
    let seen = watch(&mut hub, 2_000, 30_000);
    assert_eq!(local_ended(&seen), None);
    assert!(hub.pending_invite().is_some());
}

// spec: parent-invite/a-rejoin-window-is-open
#[test]
fn a_rejoin_window_runs_next_to_the_invite_and_the_waiting_device_takes_no_place() {
    let mut hub = hub_of(1);
    hub.handle(2_000, HubInput::ReopenJoin);
    open_local(&mut hub, 2_500);
    join(&mut hub, GRANDMA);
    let seen = watch(&mut hub, 2_500, 2_000 + REJOIN_WINDOW_MS + 5_000);
    assert!(joined(&seen).is_some(), "the device proved the code");
    assert!(
        hub.pending_invite().is_some(),
        "the invite outlives the window"
    );
    assert_eq!(hub.link_count(), 1, "no place is taken before Add");
}

// spec: parent-invite/added-at-the-baby-unit
#[test]
fn an_add_at_the_baby_unit_counts_as_a_change_for_a_connected_non_manager_parent() {
    let mut hub = hub_of(2);
    trust(&mut hub, id(1));
    tick(&mut hub, 1_500);
    open_local(&mut hub, 2_000);
    join(&mut hub, GRANDMA);
    alive(&mut hub, 3_000);
    tick(&mut hub, 3_000);
    assert_eq!(hub.manage_changes, 0, "a waiting device is no change");
    alive(&mut hub, 3_900);
    let done = answer(&mut hub, Some(true), 4_000);
    assert_eq!(hub.manage_changes, 1);
    let later = tick(&mut hub, 5_000);
    let status = [done, later].concat();
    let changes = sent(&status, id(1))
        .into_iter()
        .rev()
        .find_map(|m| match m {
            DataMessage::DeviceStatus(s) => Some(s),
            _ => None,
        });
    assert_eq!(changes.and_then(|s| s.manage_changes), Some(1));
}
