//! Tests of the manage-places messages.

use super::*;
use crate::protocol::data::{encode_data_message, parse_data_message};

fn place(id: u32, name: &str) -> ManagedPlace {
    ManagedPlace {
        id,
        name: name.into(),
        connected: false,
        manager: false,
        you: false,
        removable: true,
    }
}

fn round_trip(m: &DataMessage) -> Option<DataMessage> {
    parse_data_message(&encode_data_message(m))
}

#[test]
fn the_four_manage_messages_round_trip() {
    let all = [
        DataMessage::ManageListRequest,
        DataMessage::ManageRemove { id: 4_000_000_000 },
        DataMessage::ManageResult {
            id: 7,
            outcome: ManageOutcome::NoMoreChanges,
        },
        DataMessage::ManagePlaces {
            places: vec![place(1, "Grandma's tablet"), place(2, "")],
            connected: 1,
            changes_left: 3,
        },
    ];
    for m in all {
        assert_eq!(round_trip(&m).as_ref(), Some(&m));
    }
}

#[test]
fn every_outcome_word_round_trips() {
    for outcome in [
        ManageOutcome::Removed,
        ManageOutcome::OnlyBabyDevice,
        ManageOutcome::NoMoreChanges,
    ] {
        let m = DataMessage::ManageResult { id: 1, outcome };
        assert_eq!(round_trip(&m), Some(m));
    }
}

#[test]
fn malformed_manage_messages_are_dropped() {
    let bad = [
        r#"{"type":"manage_remove"}"#,
        r#"{"type":"manage_remove","id":-1}"#,
        r#"{"type":"manage_remove","id":4294967296}"#,
        r#"{"type":"manage_remove","id":"1"}"#,
        r#"{"type":"manage_result","id":1,"outcome":"deleted"}"#,
        r#"{"type":"manage_result","id":1}"#,
        r#"{"type":"manage_places","places":"x","connected":0,"changes_left":0}"#,
        r#"{"type":"manage_places","places":[],"connected":256,"changes_left":0}"#,
        r#"{"type":"manage_places","places":[],"connected":0}"#,
        r#"{"type":"manage_places","places":[{"id":1}],"connected":0,"changes_left":0}"#,
    ];
    for raw in bad {
        assert_eq!(parse_data_message(raw), None, "{raw}");
    }
}

#[test]
fn a_list_longer_than_the_saved_limit_is_dropped() {
    let places = (0..=MAX_MANAGED_PLACES as u32)
        .map(|i| place(i, "x"))
        .collect();
    let m = DataMessage::ManagePlaces {
        places,
        connected: 0,
        changes_left: 3,
    };
    assert_eq!(round_trip(&m), None);
}

#[test]
fn a_name_is_cleaned_on_the_wire() {
    let long = "n".repeat(500);
    let m = DataMessage::ManagePlaces {
        places: vec![place(1, &long)],
        connected: 0,
        changes_left: 3,
    };
    let Some(DataMessage::ManagePlaces { places, .. }) = round_trip(&m) else {
        panic!("a list is parsed");
    };
    assert!(places[0].name.chars().count() <= 64);
}
