//! `parent-manager-role` slice 4: the tombstone of a removed parent device lives in the hub for
//! 30 days or until delivered, at most ten, and counts as nothing else.

use super::super::test_support::{
    events, id, link_config, lose, member_mut, of_link, state_of_link, tick, trust,
};
use super::super::*;
use crate::protocol::{DataMessage, ManageOutcome, parse_data_message};

const T0: u64 = 1_800_000_000;
const DAY_S: u64 = 24 * 60 * 60;

/// Manager 0 plus `others` non-managers; with `wall`, the hub knows the wall clock from the
/// start. `old` tombstones are in the config already.
fn hub_of(others: u8, wall: bool, old: u8) -> BabyHub {
    let mut links = Vec::new();
    for n in 0..=others {
        let mut c = link_config(n);
        c.manager = n == 0;
        c.parent_name = format!("Parent {n}");
        links.push(c);
    }
    for n in 0..old {
        let mut c = link_config(50 + n);
        c.removed_at_s = Some(T0 - 100 + u64::from(n));
        links.push(c);
    }
    let mut hub = BabyHub::new(HubConfig { links }).expect("a valid hub");
    if wall {
        hub.handle(
            0,
            HubInput::Shared {
                input: LinkInput::WallClock { unix_s: T0 },
            },
        );
    }
    hub.handle(0, HubInput::Start { entropy: 7 });
    hub
}

/// The manager removes link `target`, offline beyond its grace.
fn remove(hub: &mut BabyHub, target: u8, now: u64) -> Vec<HubAction> {
    let place = hub.place_id(id(target)).expect("a place");
    member_mut(hub, id(0)).baby_message_for_test(DataMessage::ManageRemove { id: place });
    tick(hub, now)
}

/// Link 0 is trusted and the others never were; the grace of nobody runs, so removal is allowed.
fn manager_online(hub: &mut BabyHub) {
    trust(hub, id(0));
    tick(hub, 1_000);
}

fn kept(actions: &[HubAction]) -> Vec<(LinkId, u64)> {
    events(actions)
        .into_iter()
        .filter_map(|e| match e {
            HubEvent::TombstoneKept { link, removed_at_s } => Some((*link, *removed_at_s)),
            _ => None,
        })
        .collect()
}

fn ended(actions: &[HubAction]) -> Vec<(LinkId, TombstoneEnd)> {
    events(actions)
        .into_iter()
        .filter_map(|e| match e {
            HubEvent::TombstoneEnded { link, reason } => Some((*link, *reason)),
            _ => None,
        })
        .collect()
}

fn manage_result(actions: &[HubAction]) -> Option<ManageOutcome> {
    of_link(actions, id(0)).into_iter().find_map(|a| match a {
        LinkAction::SendData { text, .. } => match parse_data_message(text) {
            Some(DataMessage::ManageResult { outcome, .. }) => Some(outcome),
            _ => None,
        },
        _ => None,
    })
}

// spec: parent-manager/delivered
#[test]
fn a_removal_keeps_a_tombstone_that_holds_no_name_and_no_permission() {
    let mut hub = hub_of(1, true, 0);
    manager_online(&mut hub);
    let actions = remove(&mut hub, 1, 2_000);
    assert_eq!(manage_result(&actions), Some(ManageOutcome::Removed));
    assert_eq!(kept(&actions), vec![(id(1), T0 + 2)]);
    assert!(hub.holds_link(id(1)));
    let link = hub.link(id(1)).expect("the tombstone");
    assert!(link.is_tombstone() && !link.is_manager() && link.parent_name().is_empty());
}

// spec: parent-manager/not-a-saved-parent-not-a-place-failure-guard
#[test]
fn a_tombstone_is_not_a_saved_parent_not_listed_not_removable_and_not_a_place() {
    let mut hub = hub_of(2, true, 0);
    manager_online(&mut hub);
    let actions = remove(&mut hub, 1, 2_000);
    assert_eq!(hub.link_count(), 2, "the manager and one saved parent");
    let status = hub.status().expect("a status");
    assert_eq!(status.total, 2);
    assert!(status.links.iter().all(|l| l.link != id(1)));
    assert!(state_of_link(&hub, id(1)).is_none());
    // Not listed and not removable again; the budget stays.
    let again = remove(&mut hub, 1, 3_000);
    assert_eq!(manage_result(&again), Some(ManageOutcome::OnlyBabyDevice));
    assert!(kept(&again).is_empty());
    assert!(!events(&actions).is_empty());
}

// spec: parent-manager/not-a-saved-parent-not-a-place-failure-guard
#[test]
fn a_tombstone_never_takes_audio_or_status() {
    let mut hub = hub_of(1, true, 0);
    manager_online(&mut hub);
    remove(&mut hub, 1, 2_000);
    let actions = hub.handle(3_000, HubInput::AudioLevel { rms: 0.9 });
    assert!(
        !actions
            .iter()
            .any(|a| matches!(a, HubAction::SetMic { link, .. } if *link == id(1)))
    );
    assert!(of_link(&actions, id(1)).is_empty());
}

#[test]
fn without_a_known_wall_clock_the_pairing_is_just_dropped() {
    let mut hub = hub_of(1, false, 0);
    manager_online(&mut hub);
    let actions = remove(&mut hub, 1, 2_000);
    assert!(kept(&actions).is_empty());
    assert!(!hub.holds_link(id(1)));
}

// spec: parent-manager/delivered
#[test]
fn a_delivered_tombstone_is_purged_once_the_removed_notice_is_over() {
    let mut hub = hub_of(1, true, 0);
    manager_online(&mut hub);
    remove(&mut hub, 1, 2_000);
    member_mut(&mut hub, id(1)).end_refusal_for_test();
    let actions = tick(&mut hub, 3_000);
    assert_eq!(ended(&actions), vec![(id(1), TombstoneEnd::Delivered)]);
    assert!(!hub.holds_link(id(1)));
    let later = tick(&mut hub, 4_000);
    assert!(ended(&later).is_empty(), "once");
}

// spec: parent-manager/expires
#[test]
fn a_tombstone_expires_after_thirty_days_on_the_wall_clock() {
    let mut hub = hub_of(1, true, 0);
    manager_online(&mut hub);
    remove(&mut hub, 1, 2_000);
    // Removed at T0 + 2 s.
    let day = |d: u64| T0 + d * DAY_S;
    let just_before = hub.handle(
        3_000,
        HubInput::Shared {
            input: LinkInput::WallClock {
                unix_s: day(30) + 1,
            },
        },
    );
    assert!(ended(&just_before).is_empty());
    let over = hub.handle(
        4_000,
        HubInput::Shared {
            input: LinkInput::WallClock {
                unix_s: day(30) + 2,
            },
        },
    );
    assert_eq!(ended(&over), vec![(id(1), TombstoneEnd::Expired)]);
    assert!(!hub.holds_link(id(1)));
}

// spec: parent-manager/expires
#[test]
fn the_tombstones_of_the_config_expire_too_and_the_wall_clock_runs_on_with_the_hub_clock() {
    let mut hub = hub_of(1, true, 2);
    // 30 days after T0 - 100 the first one is over, the second one second later.
    let wall = T0 - 100 + 30 * DAY_S;
    let first = hub.handle(
        1_000,
        HubInput::Shared {
            input: LinkInput::WallClock { unix_s: wall },
        },
    );
    assert_eq!(ended(&first).len(), 1);
    let second = hub.handle(2_000, HubInput::Tick);
    assert_eq!(ended(&second).len(), 1, "the clock moved by a second");
}

#[test]
fn at_most_ten_tombstones_are_kept_and_the_oldest_makes_room() {
    let mut hub = hub_of(1, true, 10);
    manager_online(&mut hub);
    let actions = remove(&mut hub, 1, 2_000);
    // The oldest of the config (index 2, removed at T0 - 100) is dropped for the new one.
    assert_eq!(ended(&actions), vec![(id(2), TombstoneEnd::Dropped)]);
    assert_eq!(kept(&actions).len(), 1);
    assert!(!hub.holds_link(id(2)));
    assert!(hub.holds_link(id(1)));
}

#[test]
fn ten_saved_and_ten_tombstones_are_a_valid_hub_and_eleven_tombstones_are_not() {
    let mk = |saved: u8, tombs: u8| {
        let mut links: Vec<_> = (0..saved).map(link_config).collect();
        for n in 0..tombs {
            let mut c = link_config(100 + n);
            c.removed_at_s = Some(T0);
            links.push(c);
        }
        BabyHub::new(HubConfig { links })
    };
    assert!(mk(10, 10).is_ok());
    assert!(mk(10, 11).is_err());
    assert!(mk(11, 0).is_err());
    assert!(mk(0, 3).is_err(), "a hub needs a saved parent");
    assert_eq!(mk(10, 10).expect("valid").link_count(), 10);
}

// spec: parent-manager/answers-in-the-join-window-only
#[test]
fn a_tombstone_opens_only_in_a_window_and_not_after_the_join_window() {
    let mut hub = hub_of(1, true, 1);
    manager_online(&mut hub);
    let tomb = id(2);
    tick(&mut hub, 1_000 + JOIN_WINDOW_MS);
    assert!(hub.grace.is_released(tomb), "closed after the join window");
    let quiet = tick(&mut hub, 1_000 + JOIN_WINDOW_MS + 60_000);
    assert!(
        of_link(&quiet, tomb).is_empty(),
        "opens nothing outside a window"
    );
    let rejoin = hub.handle(1_000 + JOIN_WINDOW_MS + 61_000, HubInput::ReopenJoin);
    assert!(
        !of_link(&rejoin, tomb).is_empty(),
        "a rejoin window opens its mailboxes"
    );
}

#[test]
fn a_manager_going_offline_never_gives_a_tombstone_a_place_through_the_grace_rules() {
    let mut hub = hub_of(1, true, 1);
    manager_online(&mut hub);
    lose(&mut hub, id(0));
    tick(&mut hub, 2_000);
    let status = hub.status().expect("status");
    assert_eq!(status.connected, 0);
    assert_eq!(status.total, 2);
}

#[test]
fn a_tombstone_takes_no_audio_tail_setting() {
    // spec: audio-monitoring/several-parents-share-one-tail
    let hub = hub_of(1, true, 1);
    let tail = LinkInput::SetAudioTail { tail_ms: 5_000 };
    assert!(
        hub.tombstone_ignores(id(2), &tail),
        "a tombstone ignores it"
    );
    assert!(
        !hub.tombstone_ignores(id(1), &tail),
        "a saved pairing takes it"
    );
    assert!(!hub.tombstone_ignores(id(2), &LinkInput::AcknowledgeAlarm));
}
