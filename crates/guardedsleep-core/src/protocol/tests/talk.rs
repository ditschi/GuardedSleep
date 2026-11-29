//! The talk-back messages: wire shapes, ids and reasons.

use super::common::parse;
use crate::protocol::{
    DataMessage, PlaybackResult, TalkDenyReason, TalkEndWire, encode_data_message,
    parse_data_message_v2_legacy,
};

fn assert_wire(m: DataMessage, wire: &str) {
    assert_eq!(encode_data_message(&m), wire);
    assert_eq!(parse(wire), Some(m));
}

fn deny(reason: Option<TalkDenyReason>) -> DataMessage {
    DataMessage::TalkDeny { id: 7, reason }
}

fn end(reason: Option<TalkEndWire>) -> DataMessage {
    DataMessage::TalkEnd { id: 7, reason }
}

#[test]
fn requests_and_grants_keep_their_wire_shape() {
    assert_wire(
        DataMessage::TalkRequest { id: 7 },
        r#"{"type":"talk_request","v":3,"id":7}"#,
    );
    assert_wire(
        DataMessage::TalkGrant {
            id: 7,
            max_ms: 30_000,
        },
        r#"{"type":"talk_grant","v":3,"id":7,"max_ms":30000}"#,
    );
    assert_wire(
        DataMessage::TalkPlayback {
            id: 7,
            result: PlaybackResult::Unconfirmed,
        },
        r#"{"type":"talk_playback","v":3,"id":7,"result":"unconfirmed"}"#,
    );
}

#[test]
fn denials_keep_their_wire_shape() {
    assert_wire(
        deny(Some(TalkDenyReason::Busy)),
        r#"{"type":"talk_deny","v":3,"id":7,"reason":"busy"}"#,
    );
    assert_wire(
        deny(Some(TalkDenyReason::Cooldown {
            retry_in_ms: 12_000,
        })),
        r#"{"type":"talk_deny","v":3,"id":7,"reason":"cooldown","retry_in_ms":12000}"#,
    );
    assert_wire(
        deny(Some(TalkDenyReason::Budget { retry_in_ms: 1 })),
        r#"{"type":"talk_deny","v":3,"id":7,"reason":"budget","retry_in_ms":1}"#,
    );
    assert_wire(deny(None), r#"{"type":"talk_deny","v":3,"id":7}"#);
}

#[test]
fn ends_keep_their_wire_shape() {
    assert_wire(end(None), r#"{"type":"talk_end","v":3,"id":7}"#);
    assert_wire(
        end(Some(TalkEndWire::SwitchedOff)),
        r#"{"type":"talk_end","v":3,"id":7,"reason":"switched_off"}"#,
    );
}

#[test]
fn every_simple_deny_reason_parses() {
    for reason in ["off", "unsupported", "muted", "busy", "rate"] {
        let raw = format!(r#"{{"type":"talk_deny","v":3,"id":1,"reason":"{reason}"}}"#);
        assert!(matches!(
            parse(&raw),
            Some(DataMessage::TalkDeny {
                reason: Some(_),
                ..
            })
        ));
    }
}

#[test]
fn talk_messages_need_a_valid_id_and_protocol_v3() {
    for raw in [
        r#"{"type":"talk_request","v":3}"#,
        r#"{"type":"talk_request","v":3,"id":"1"}"#,
        r#"{"type":"talk_request","v":3,"id":-1}"#,
        r#"{"type":"talk_request","v":3,"id":1.5}"#,
        r#"{"type":"talk_request","v":3,"id":null}"#,
        r#"{"type":"talk_request","v":2,"id":1}"#,
        r#"{"type":"talk_request","id":1}"#,
        r#"{"type":"talk_grant","v":3,"id":1}"#,
        r#"{"type":"talk_grant","v":3,"max_ms":1}"#,
        r#"{"type":"talk_grant","v":3,"id":1,"max_ms":-5}"#,
        r#"{"type":"talk_end","v":3}"#,
        r#"{"type":"talk_deny","v":3,"reason":"busy"}"#,
        r#"{"type":"talk_playback","v":3,"id":1}"#,
        r#"{"type":"talk_playback","v":3,"id":1,"result":"loud"}"#,
        r#"{"type":"talk_playback","v":3,"id":1,"result":7}"#,
    ] {
        assert_eq!(parse(raw), None, "{raw}");
    }
    assert_eq!(
        parse_data_message_v2_legacy(r#"{"type":"talk_request","v":2,"id":1}"#),
        None
    );
}

#[test]
fn an_unknown_deny_reason_parses_as_none() {
    for raw in [
        r#"{"type":"talk_deny","v":3,"id":4,"reason":"too_loud"}"#,
        r#"{"type":"talk_deny","v":3,"id":4,"reason":7}"#,
        // a cooldown without its hint, or with an absurd one, has no usable reason
        r#"{"type":"talk_deny","v":3,"id":4,"reason":"cooldown"}"#,
        r#"{"type":"talk_deny","v":3,"id":4,"reason":"budget","retry_in_ms":99999999}"#,
    ] {
        assert_eq!(
            parse(raw),
            Some(DataMessage::TalkDeny {
                id: 4,
                reason: None
            }),
            "{raw}"
        );
    }
}

#[test]
fn extra_fields_of_a_talk_end_are_ignored() {
    assert_eq!(
        parse(r#"{"type":"talk_end","v":3,"id":9,"future":true}"#),
        Some(DataMessage::TalkEnd {
            id: 9,
            reason: None
        })
    );
}

#[test]
fn every_talk_end_reason_word_parses() {
    for (word, want) in [
        ("released", TalkEndWire::Released),
        ("limit", TalkEndWire::Limit),
        ("switched_off", TalkEndWire::SwitchedOff),
        ("link", TalkEndWire::Link),
    ] {
        let raw = format!(r#"{{"type":"talk_end","v":3,"id":3,"reason":"{word}"}}"#);
        assert_eq!(
            parse(&raw),
            Some(DataMessage::TalkEnd {
                id: 3,
                reason: Some(want)
            })
        );
    }
}

#[test]
fn a_missing_or_unknown_talk_end_reason_is_no_reason() {
    for raw in [
        r#"{"type":"talk_end","v":3,"id":3}"#,
        r#"{"type":"talk_end","v":3,"id":3,"reason":"bored"}"#,
        r#"{"type":"talk_end","v":3,"id":3,"reason":4}"#,
    ] {
        assert_eq!(
            parse(raw),
            Some(DataMessage::TalkEnd {
                id: 3,
                reason: None
            }),
            "{raw}"
        );
    }
}

#[test]
fn no_message_can_change_the_talk_back_settings() {
    // Settings are a local input of the baby platform; nothing on the wire maps to them.
    for raw in [
        r#"{"type":"set_talk_back","v":3,"enabled":true,"level":"high","chime":false}"#,
        r#"{"type":"talk_settings","v":3,"enabled":true}"#,
    ] {
        assert_eq!(parse(raw), None, "{raw}");
    }
    // A request that carries settings fields is still only a request.
    assert_eq!(
        parse(r#"{"type":"talk_request","v":3,"id":2,"enabled":true,"level":"high"}"#),
        Some(DataMessage::TalkRequest { id: 2 })
    );
}
