//! `one-quiet-rule` slice 3 (red): the four child state messages on the wire: round trip, strict
//! parsing and the 512 byte limit (`link-supervision`, "Child state messages").

use super::common::parse;
use crate::protocol::{ChildStateMode, ChildStateReason, DataMessage, encode_data_message};

fn samples() -> Vec<DataMessage> {
    vec![
        DataMessage::ChildState {
            id: 3,
            mode: ChildStateMode::Visit,
            lease_ms: 90_000,
            reason: None,
        },
        DataMessage::ChildState {
            id: 3,
            mode: ChildStateMode::End,
            lease_ms: 0,
            reason: Some(ChildStateReason::Stopped),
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
            name: "Anna".into(),
        },
        DataMessage::ChildStateOther {
            id: 4,
            mode: ChildStateMode::None,
            lease_ms: 0,
            reason: None,
            name: String::new(),
        },
        DataMessage::ChildStateSeen { id: 3 },
    ]
}

// spec: link-supervision/child-state-messages
#[test]
fn the_four_messages_round_trip() {
    for m in samples() {
        let text = encode_data_message(&m);
        assert_eq!(parse(&text), Some(m), "{text}");
    }
}

// spec: link-supervision/child-state-hygiene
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

// spec: link-supervision/child-state-hygiene
#[test]
fn a_child_state_of_512_bytes_parses_and_one_of_513_does_not() {
    let base = r#"{"type":"child_state","v":3,"id":1,"mode":"visit","lease_ms":90000}"#;
    let pad = |n: usize| format!("{base}{}", " ".repeat(n - base.len()));
    assert!(parse(&pad(512)).is_some(), "512 bytes");
    assert_eq!(parse(&pad(513)), None, "513 bytes");
}

// spec: link-supervision/child-state-name
#[test]
fn a_64_character_name_of_four_byte_characters_fits_in_512_bytes() {
    let m = DataMessage::ChildStateOther {
        id: u64::from(u32::MAX),
        mode: ChildStateMode::Stay,
        lease_ms: 90_000,
        reason: Some(ChildStateReason::Unanswered),
        name: "😀".repeat(64),
    };
    let text = encode_data_message(&m);
    assert!(text.len() <= 512, "{} bytes", text.len());
    assert_eq!(parse(&text), Some(m));
}

// spec: link-supervision/child-state-old-ack
#[test]
fn the_old_claim_messages_still_parse_until_the_green_step_replaces_them() {
    assert!(parse(r#"{"type":"noise_ack","v":3,"event":{"nonce":7,"seq":2}}"#).is_some());
}
