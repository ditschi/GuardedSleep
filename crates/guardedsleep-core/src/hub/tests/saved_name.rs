//! The name of a parent device in the child-state lines: the name the baby unit's user saved wins
//! over the one the parent device announces (`one-quiet-rule`, owner 2026-12-21). Anna (link 0)
//! holds, Ben (link 1) is the other one; both announce their name.
// aihealth: disable=primitive_obsession -- the helpers take a link number and a clock reading in ms, like the fake-clock tests they serve

use super::super::test_support::*;
use super::super::*;
use super::child_state::{T0, named_hub, others, results, start};
use super::remote_gate::deliver;
use crate::protocol::DataMessage;

fn save(hub: &mut BabyHub, link: u8, name: &str) {
    hub.handle(
        T0,
        HubInput::SetSavedName {
            link: id(link),
            name: name.into(),
        },
    );
}

fn other_name_for_ben(hub: &mut BabyHub, msg_id: u64) -> String {
    let out = deliver(hub, id(0), T0 + 500 * msg_id, &start(msg_id, "visit"));
    match &others(&out, 1)[..] {
        [DataMessage::ChildStateOther { name, .. }] => name.clone(),
        other => panic!("{other:?}"),
    }
}

// spec: link-supervision/the-baby-unit-s-saved-name-wins
#[test]
fn the_saved_name_wins_in_the_relayed_state() {
    let mut hub = named_hub();
    save(&mut hub, 0, "Mum");
    assert_eq!(other_name_for_ben(&mut hub, 1), "Mum");
}

// spec: link-supervision/the-baby-unit-s-saved-name-wins
#[test]
fn the_saved_name_wins_in_the_answer_to_the_other_parent() {
    let mut hub = named_hub();
    save(&mut hub, 0, "Mum");
    deliver(&mut hub, id(0), T0, &start(1, "visit"));
    let out = deliver(&mut hub, id(1), T0 + 2_000, &start(7, "visit"));
    let got = results(&out, 1);
    assert!(
        matches!(&got[..], [DataMessage::ChildStateResult { id: 7, held: true, other_name, .. }] if other_name == "Mum"),
        "{got:?}"
    );
}

// spec: link-supervision/an-announcement-never-replaces-the-saved-name
#[test]
fn a_later_announcement_does_not_replace_the_saved_name() {
    let mut hub = named_hub();
    save(&mut hub, 0, "Mum");
    announce(&mut hub, id(0), "Pixel 8");
    assert_eq!(other_name_for_ben(&mut hub, 1), "Mum");
}

// spec: link-supervision/the-baby-unit-s-saved-name-wins
#[test]
fn a_rename_while_a_visit_runs_changes_the_next_message() {
    let mut hub = named_hub();
    assert_eq!(other_name_for_ben(&mut hub, 1), "Anna");
    save(&mut hub, 0, "Mum");
    let out = deliver(&mut hub, id(0), T0 + 20_000, &start(2, "refresh"));
    let got = others(&out, 1);
    assert!(
        got.iter()
            .all(|m| matches!(m, DataMessage::ChildStateOther { name, .. } if name == "Mum")),
        "{got:?}"
    );
}

// spec: link-supervision/an-empty-saved-name-falls-back
#[test]
fn an_empty_saved_name_falls_back_to_the_announced_one() {
    let mut hub = named_hub();
    save(&mut hub, 0, "Mum");
    save(&mut hub, 0, "  ");
    assert_eq!(other_name_for_ben(&mut hub, 1), "Anna");
}

// spec: link-supervision/the-baby-unit-s-saved-name-wins
#[test]
fn a_hostile_saved_name_is_cleaned_like_an_announced_one() {
    let mut hub = named_hub();
    let long = format!("Mum\u{202e}\n{}", "x".repeat(80));
    save(&mut hub, 0, &long);
    let name = other_name_for_ben(&mut hub, 1);
    assert!(name.starts_with("Mum"), "{name:?}");
    assert!(name.chars().count() <= 64, "{name:?}");
    assert!(!name.contains(['\n', '\u{202e}']), "{name:?}");
}

fn place_names(hub: &mut BabyHub, now: u64) -> Vec<String> {
    let out = super::remove::ask(hub, id(0), DataMessage::ManageListRequest, now);
    let places = super::remove::places_of(&out, id(0)).expect("a list");
    places.into_iter().map(|p| p.name).collect()
}

// spec: parent-manager/places-show-the-saved-name
#[test]
fn the_places_list_shows_the_saved_name() {
    let mut hub = super::remove::hub_of(&[false]);
    super::remove::both_connected(&mut hub);
    save(&mut hub, 1, "Grandma");
    assert_eq!(place_names(&mut hub, 2_000), ["Parent 0", "Grandma"]);
}

// spec: parent-manager/places-show-the-saved-name
#[test]
fn the_places_list_falls_back_to_the_announced_name() {
    let mut hub = super::remove::hub_of(&[false]);
    super::remove::both_connected(&mut hub);
    save(&mut hub, 1, "Grandma");
    save(&mut hub, 1, " ");
    assert_eq!(place_names(&mut hub, 2_000), ["Parent 0", "Parent 1"]);
}

// spec: parent-manager/places-show-the-saved-name
#[test]
fn a_rename_while_monitoring_shows_in_the_next_places_list() {
    let mut hub = super::remove::hub_of(&[false]);
    super::remove::both_connected(&mut hub);
    assert_eq!(place_names(&mut hub, 2_000), ["Parent 0", "Parent 1"]);
    save(&mut hub, 1, "Grandma");
    assert_eq!(place_names(&mut hub, 3_000), ["Parent 0", "Grandma"]);
}
