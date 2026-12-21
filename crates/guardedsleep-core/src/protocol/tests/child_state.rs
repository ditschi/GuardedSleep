//! `one-quiet-rule` slice 3 (red): the four child state messages on the wire: round trip, strict
//! parsing and the 512 byte limit (`link-supervision`, "Child state messages").

use super::common::parse;
use crate::protocol::{
    ChildStateMode, ChildStateReason, DataMessage, encode_data_message, is_oversize_child_state,
};

fn samples() -> Vec<DataMessage> {
    vec![
        DataMessage::ChildState {
            id: 3,
            mode: ChildStateMode::Visit,
            lease_ms: 90_000,
            reason: None,
            ask_in_ms: None,
        },
        DataMessage::ChildState {
            id: 3,
            mode: ChildStateMode::End,
            lease_ms: 0,
            reason: Some(ChildStateReason::Stopped),
            ask_in_ms: None,
        },
        DataMessage::ChildStateResult {
            id: 3,
            delivered: true,
            nobody_else: false,
            held: false,
            ask: false,
            other_name: "Ben".into(),
        },
        DataMessage::ChildStateOther {
            id: 3,
            mode: ChildStateMode::End,
            lease_ms: 0,
            reason: Some(ChildStateReason::Lost),
            ask_in_ms: None,
            name: "Anna".into(),
        },
        DataMessage::ChildStateOther {
            id: 4,
            mode: ChildStateMode::None,
            lease_ms: 0,
            reason: None,
            ask_in_ms: None,
            name: String::new(),
        },
        DataMessage::ChildStateSeen { id: 3 },
    ]
}

// spec: link-supervision/the-hub-adds-the-holder-s-name
#[test]
fn the_four_messages_round_trip() {
    for m in samples() {
        let text = encode_data_message(&m);
        assert_eq!(parse(&text), Some(m), "{text}");
    }
}

// spec: link-supervision/a-parent-sends-a-name-failure
#[test]
fn a_child_state_with_a_name_an_unknown_mode_or_reason_or_extra_field_is_rejected() {
    for text in [
        r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000,"name":"x"}"#,
        r#"{"type":"child_state","v":3,"id":1,"mode":"play","lease_ms":90000}"#,
        r#"{"type":"child_state","v":3,"id":1,"mode":"end","lease_ms":0,"reason":"bored"}"#,
        r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000,"extra":1}"#,
        r#"{"type":"child_state","v":3,"mode":"visit","lease_ms":90000}"#,
        r#"{"type":"child_state","v":3,"id":-1,"mode":"visit","lease_ms":90000}"#,
        r#"{"type":"child_state_seen","v":3}"#,
    ] {
        assert_eq!(parse(text), None, "{text}");
    }
}

// spec: link-supervision/an-oversize-or-too-frequent-message-is-dropped-failure
#[test]
fn a_child_state_of_512_bytes_parses_and_one_of_513_does_not() {
    let base = r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000}"#;
    let pad = |n: usize| format!("{base}{}", " ".repeat(n - base.len()));
    assert!(parse(&pad(512)).is_some(), "512 bytes");
    assert_eq!(parse(&pad(513)), None, "513 bytes");
}

// spec: link-supervision/a-long-name-is-cut
#[test]
fn a_64_character_name_of_four_byte_characters_fits_in_512_bytes() {
    let m = DataMessage::ChildStateOther {
        id: u64::from(u32::MAX),
        mode: ChildStateMode::End,
        lease_ms: 0,
        reason: Some(ChildStateReason::Unconfirmed),
        ask_in_ms: None,
        name: "😀".repeat(64),
    };
    let text = encode_data_message(&m);
    assert!(text.len() <= 512, "{} bytes", text.len());
    assert_eq!(parse(&text), Some(m));
}

// spec: link-supervision/the-other-parent-reads-the-time-of-the-next-question
#[test]
fn ask_in_ms_round_trips_on_a_visit_and_a_refresh_and_is_optional() {
    for mode in [ChildStateMode::Visit, ChildStateMode::Refresh] {
        let m = DataMessage::ChildState {
            id: 5,
            mode,
            lease_ms: 90_000,
            reason: None,
            ask_in_ms: Some(1_800_000),
        };
        assert_eq!(parse(&encode_data_message(&m)), Some(m));
        let o = DataMessage::ChildStateOther {
            id: 5,
            mode,
            lease_ms: 90_000,
            reason: None,
            ask_in_ms: Some(0),
            name: "Anna".into(),
        };
        assert_eq!(parse(&encode_data_message(&o)), Some(o));
    }
    let plain = r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000}"#;
    assert!(matches!(
        parse(plain),
        Some(DataMessage::ChildState {
            ask_in_ms: None,
            ..
        })
    ));
    let m = DataMessage::ChildState {
        id: 5,
        mode: ChildStateMode::Visit,
        lease_ms: 90_000,
        reason: None,
        ask_in_ms: None,
    };
    assert!(!encode_data_message(&m).contains("ask_in_ms"));
}

// spec: link-supervision/the-other-parent-reads-the-time-of-the-next-question
#[test]
fn ask_in_ms_above_30_minutes_or_on_a_stay_or_end_or_not_a_number_is_rejected() {
    for text in [
        r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000,"ask_in_ms":1800001}"#,
        r#"{"type":"child_state","v":3,"id":1,"mode":"stay","lease_ms":90000,"ask_in_ms":1000}"#,
        r#"{"type":"child_state","v":3,"id":1,"mode":"end","lease_ms":0,"reason":"ended","ask_in_ms":0}"#,
        r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000,"ask_in_ms":-1}"#,
        r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000,"ask_in_ms":"5"}"#,
        r#"{"type":"child_state_other","v":3,"id":1,"mode":"stay","lease_ms":90000,"ask_in_ms":5,"name":"A"}"#,
    ] {
        assert_eq!(parse(text), None, "{text}");
    }
}

#[test]
fn only_a_child_state_message_over_512_bytes_counts_as_oversize() {
    let base = r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000}"#;
    let pad = |n: usize| format!("{base}{}", " ".repeat(n - base.len()));
    assert!(!is_oversize_child_state(&pad(512)), "512 bytes still fit");
    assert!(is_oversize_child_state(&pad(513)), "513 bytes are dropped");
    // The size alone is no reason: another message of any length is not counted here.
    let other = format!(r#"{{"type":"ping","pad":"{}"}}"#, "x".repeat(600));
    assert!(!is_oversize_child_state(&other));
}

#[test]
fn a_start_or_refresh_needs_a_lease_and_only_an_end_or_none_may_have_none() {
    for mode in ["visit", "stay", "refresh"] {
        let zero = format!(r#"{{"type":"child_state","v":3,"id":1,"mode":"{mode}","lease_ms":0}}"#);
        assert_eq!(parse(&zero), None, "{zero}");
        let one = format!(r#"{{"type":"child_state","v":3,"id":1,"mode":"{mode}","lease_ms":1}}"#);
        assert!(parse(&one).is_some(), "{one}");
        let none = format!(r#"{{"type":"child_state","v":3,"id":1,"mode":"{mode}"}}"#);
        assert_eq!(parse(&none), None, "a missing lease is refused: {none}");
    }
    let end = r#"{"type":"child_state","v":3,"id":1,"mode":"end","lease_ms":0}"#;
    assert!(parse(end).is_some());
    let end_without = r#"{"type":"child_state","v":3,"id":1,"mode":"end"}"#;
    assert!(
        parse(end_without).is_some(),
        "an end may leave the lease out"
    );
}
