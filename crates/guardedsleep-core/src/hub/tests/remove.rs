//! `parent-manager-role` slice 3: a manager removes an offline non-manager. The decision is the
//! hub's; the platform only deletes the pairing that `ParentRemoved` names.

use super::super::test_support::{
    events, id, link_config, lose, of_link, state_of_link, tick, trust, verify_only,
};
use super::super::*;
use crate::protocol::Talker;
use crate::protocol::{ManageOutcome, ManagedPlace, parse_data_message};

/// Link 0 is the manager; the others are listed with their manager flag and a name.
fn hub_of(others: &[bool]) -> BabyHub {
    let mut links = Vec::new();
    for (i, manager) in std::iter::once(&true).chain(others).enumerate() {
        let n = u8::try_from(i).expect("small");
        let mut c = link_config(n);
        c.manager = *manager;
        c.parent_name = format!("Parent {n}");
        links.push(c);
    }
    let mut hub = BabyHub::new(HubConfig { links }).expect("a valid hub");
    hub.handle(0, HubInput::Start { entropy: 7 });
    hub
}

/// The messages the hub sent to link `link`'s parent in `actions`.
fn sent(actions: &[HubAction], link: LinkId) -> Vec<DataMessage> {
    of_link(actions, link)
        .into_iter()
        .filter_map(|a| match a {
            LinkAction::SendData { text, .. } => parse_data_message(text),
            _ => None,
        })
        .collect()
}

fn manage_messages(actions: &[HubAction], link: LinkId) -> Vec<DataMessage> {
    sent(actions, link)
        .into_iter()
        .filter(|m| {
            matches!(
                m,
                DataMessage::ManagePlaces { .. } | DataMessage::ManageResult { .. }
            )
        })
        .collect()
}

fn ask(hub: &mut BabyHub, from: LinkId, msg: DataMessage, now: u64) -> Vec<HubAction> {
    hub.links[usize::from(from.0)]
        .as_mut()
        .expect("a member")
        .baby_message_for_test(msg);
    tick(hub, now)
}

fn remove(hub: &mut BabyHub, from: LinkId, target: LinkId, now: u64) -> Vec<HubAction> {
    let place = hub.place_id(target).expect("a place");
    ask(hub, from, DataMessage::ManageRemove { id: place }, now)
}

/// The manager `from` asked for `target`, and the hub said "only the baby device" and kept it.
fn assert_refused(hub: &mut BabyHub, target: LinkId, now: u64) {
    let actions = remove(hub, id(0), target, now);
    assert!(!removed(&actions, target));
    assert_eq!(
        result_of(&actions, id(0)),
        Some(ManageOutcome::OnlyBabyDevice)
    );
    assert!(hub.holds_link(target));
}

/// `(from, target)`: the request got no answer and removed nothing.
fn assert_ignored(hub: &mut BabyHub, (from, target): (LinkId, LinkId), now: u64) {
    let actions = remove(hub, from, target, now);
    assert!(!removed(&actions, target));
    assert!(manage_messages(&actions, from).is_empty());
    assert!(hub.holds_link(target));
}

fn result_of(actions: &[HubAction], to: LinkId) -> Option<ManageOutcome> {
    sent(actions, to).into_iter().find_map(|m| match m {
        DataMessage::ManageResult { outcome, .. } => Some(outcome),
        _ => None,
    })
}

fn removed(actions: &[HubAction], link: LinkId) -> bool {
    events(actions).contains(&&HubEvent::ParentRemoved { link })
}

/// The manager (0) and the target (1) are trusted.
fn both_connected(hub: &mut BabyHub) {
    trust(hub, id(0));
    trust(hub, id(1));
    tick(hub, 1_000);
}

/// The manager (0) and the target (1) are trusted; the target's phone then goes away and its
/// grace window passes. Returns the time after which nothing holds the place any more.
fn target_offline_beyond_grace(hub: &mut BabyHub) -> u64 {
    both_connected(hub);
    lose(hub, id(1));
    tick(hub, 2_000);
    2_000 + PARENT_GRACE_MS + 1_000
}

// spec: parent-manager/remove-a-parent-device-that-is-offline
#[test]
fn a_manager_removes_an_offline_non_manager() {
    let mut hub = hub_of(&[false]);
    let later = target_offline_beyond_grace(&mut hub);
    let actions = remove(&mut hub, id(0), id(1), later);
    assert!(removed(&actions, id(1)));
    assert_eq!(result_of(&actions, id(0)), Some(ManageOutcome::Removed));
    assert!(!hub.holds_link(id(1)));
    assert!(hub.place_id(id(1)).is_none());
}

// spec: parent-manager/dad-is-listening-failure
#[test]
fn a_connected_parent_is_not_removed() {
    let mut hub = hub_of(&[false]);
    both_connected(&mut hub);
    assert_refused(&mut hub, id(1), 2_000);
}

// spec: parent-manager/remove-a-manager-failure
#[test]
fn a_manager_is_not_removed_by_a_manager() {
    let mut hub = hub_of(&[true]);
    let later = target_offline_beyond_grace(&mut hub);
    assert_refused(&mut hub, id(1), later);
}

// spec: parent-manager/not-a-manager-failure
#[test]
fn a_parent_without_the_permission_is_ignored() {
    let mut hub = hub_of(&[false, false]);
    trust(&mut hub, id(0));
    trust(&mut hub, id(1));
    tick(&mut hub, 1_000);
    lose(&mut hub, id(2));
    let later = 2_000 + PARENT_GRACE_MS;
    assert_ignored(&mut hub, (id(1), id(2)), later);
}

// spec: parent-manager/request-without-the-parent-secret-attack
#[test]
fn a_connection_that_did_not_prove_the_parent_secret_is_ignored() {
    let mut hub = hub_of(&[false]);
    verify_only(&mut hub, id(0));
    tick(&mut hub, 1_000);
    let later = 1_000 + PARENT_GRACE_MS + 1_000;
    assert_ignored(&mut hub, (id(0), id(1)), later);
}

// spec: parent-manager/removal-loop-attack
#[test]
fn the_fourth_removal_of_a_session_is_refused() {
    let mut hub = hub_of(&[false, false, false, false]);
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    let later = 1_000 + PARENT_GRACE_MS + 1_000;
    for target in 1..=3 {
        let actions = remove(&mut hub, id(0), id(target), later);
        assert_eq!(result_of(&actions, id(0)), Some(ManageOutcome::Removed));
    }
    let actions = remove(&mut hub, id(0), id(4), later);
    assert!(!removed(&actions, id(4)));
    assert_eq!(
        result_of(&actions, id(0)),
        Some(ManageOutcome::NoMoreChanges)
    );
    assert!(hub.holds_link(id(4)));
    // A new run of the baby unit gives the budget back.
    hub.handle(later + 10, HubInput::Stop);
    hub.handle(later + 20, HubInput::Start { entropy: 9 });
    trust(&mut hub, id(0));
    tick(&mut hub, later + 1_000);
    let again = remove(&mut hub, id(0), id(4), later + 2_000 + PARENT_GRACE_MS);
    assert_eq!(result_of(&again, id(0)), Some(ManageOutcome::Removed));
}

// spec: parent-manager/pause-set-by-the-removed-parent
#[test]
fn the_pause_of_the_removed_parent_ends_with_the_removal() {
    let mut hub = hub_of(&[false]);
    let later = target_offline_beyond_grace(&mut hub);
    hub.talk.begin_pause(crate::time::MonoMs::new(1_500), 1);
    assert!(hub.talk.is_paused());
    remove(&mut hub, id(0), id(1), later);
    assert!(!hub.talk.is_paused());
    assert_eq!(hub.talk.talker_for(0), Talker::None);
}

// spec: parent-manager/slot-is-free
#[test]
fn a_removed_place_is_gone_from_the_list_and_the_count() {
    let mut hub = hub_of(&[false, false]);
    let later = target_offline_beyond_grace(&mut hub);
    let actions = remove(&mut hub, id(0), id(1), later);
    let places = places_of(&actions, id(0)).expect("a refreshed list");
    assert_eq!(places.len(), 2);
    assert!(places.iter().all(|p| p.name != "Parent 1"));
}

// spec: pairing/names-on-the-manage-places-screen
#[test]
fn the_list_names_the_devices_by_the_name_they_sent() {
    let mut hub = hub_of(&[false]);
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    let actions = ask(&mut hub, id(0), DataMessage::ManageListRequest, 2_000);
    let places = places_of(&actions, id(0)).expect("a list");
    assert_eq!(places.len(), 2);
    let me = places.iter().find(|p| p.you).expect("the asker");
    assert_eq!(me.name, "Parent 0");
    assert!(me.manager && me.connected && !me.removable);
    let other = places.iter().find(|p| !p.you).expect("the other");
    assert_eq!(other.name, "Parent 1");
}

// spec: link-supervision/removal-does-not-touch-running-links-failure-guard
#[test]
fn a_removal_leaves_the_running_links_alone() {
    let mut hub = hub_of(&[false, false]);
    trust(&mut hub, id(0));
    trust(&mut hub, id(2));
    trust(&mut hub, id(1));
    tick(&mut hub, 1_000);
    lose(&mut hub, id(1));
    tick(&mut hub, 2_000);
    let actions = remove(&mut hub, id(0), id(1), 2_000 + PARENT_GRACE_MS + 1_000);
    assert!(removed(&actions, id(1)));
    for link in [id(0), id(2)] {
        assert_eq!(state_of_link(&hub, link), Some(HubLinkState::Connected));
    }
    assert!(
        !events(&actions)
            .iter()
            .any(|e| matches!(e, HubEvent::LinkReleased { link, .. } if *link != id(1)))
    );
}

#[test]
fn a_parent_in_its_grace_window_is_not_removed() {
    let mut hub = hub_of(&[false]);
    target_offline_beyond_grace(&mut hub);
    let actions = remove(&mut hub, id(0), id(1), 3_000);
    assert_eq!(
        result_of(&actions, id(0)),
        Some(ManageOutcome::OnlyBabyDevice)
    );
    assert!(hub.holds_link(id(1)));
}

fn places_of(actions: &[HubAction], to: LinkId) -> Option<Vec<ManagedPlace>> {
    sent(actions, to).into_iter().rev().find_map(|m| match m {
        DataMessage::ManagePlaces { places, .. } => Some(places),
        _ => None,
    })
}

fn status_to(actions: &[HubAction], to: LinkId) -> Option<crate::protocol::DeviceStatus> {
    sent(actions, to).into_iter().rev().find_map(|m| match m {
        DataMessage::DeviceStatus(s) => Some(s),
        _ => None,
    })
}

// spec: parent-manager/the-parent-is-told-before-it-asks
#[test]
fn every_parent_status_carries_the_permission_and_the_changes_of_the_night() {
    let mut hub = hub_of(&[false]);
    let later = target_offline_beyond_grace(&mut hub);
    let actions = remove(&mut hub, id(0), id(1), later);
    let manager = status_to(&actions, id(0)).expect("the manager hears of the change");
    assert_eq!(manager.manager, Some(true));
    assert_eq!(manager.manage_changes, Some(1));
}

#[test]
fn a_status_follows_a_change_of_the_permission() {
    let mut hub = hub_of(&[false]);
    both_connected(&mut hub);
    let flag = |hub: &mut BabyHub, manager, now| {
        let input = HubInput::SetManager {
            link: id(1),
            manager,
        };
        status_to(&hub.handle(now, input), id(1)).and_then(|s| s.manager)
    };
    assert_eq!(flag(&mut hub, true, 2_000), Some(true));
    assert_eq!(flag(&mut hub, false, 3_000), Some(false));
}
