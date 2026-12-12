//! Tests of the invite messages.

use super::*;
use crate::protocol::data::{encode_data_message, parse_data_message};

fn round_trip(m: &DataMessage) -> Option<DataMessage> {
    parse_data_message(&encode_data_message(m))
}

#[test]
fn the_six_invite_messages_round_trip() {
    let all = [
        DataMessage::InviteRequest,
        DataMessage::InviteOffer {
            invite: r#"{"v":4}"#.into(),
        },
        DataMessage::InviteRefused {
            reason: InviteRefusal::Busy,
        },
        DataMessage::InviteCancel,
        DataMessage::InviteJoined {
            device_name: "Grandma's tablet".into(),
            check: "0427".into(),
        },
        DataMessage::InviteConfirm { accept: true },
    ];
    for m in all {
        assert_eq!(round_trip(&m).as_ref(), Some(&m));
    }
}

#[test]
fn every_refusal_word_round_trips() {
    for reason in [
        InviteRefusal::NoMoreChanges,
        InviteRefusal::Busy,
        InviteRefusal::Full,
        InviteRefusal::Unavailable,
        InviteRefusal::Burned,
        InviteRefusal::Expired,
    ] {
        let m = DataMessage::InviteRefused { reason };
        assert_eq!(round_trip(&m), Some(m));
    }
}

#[test]
fn malformed_invite_messages_are_dropped() {
    let too_long = "x".repeat(MAX_INVITE_BYTES + 1);
    let bad = [
        r#"{"type":"invite_offer"}"#.to_owned(),
        r#"{"type":"invite_offer","invite":""}"#.to_owned(),
        format!(r#"{{"type":"invite_offer","invite":"{too_long}"}}"#),
        r#"{"type":"invite_refused","reason":"nope"}"#.to_owned(),
        r#"{"type":"invite_joined","device_name":"a","check":"12"}"#.to_owned(),
        r#"{"type":"invite_joined","device_name":"a","check":"12a4"}"#.to_owned(),
        r#"{"type":"invite_joined","device_name":"a","check":"12345"}"#.to_owned(),
        r#"{"type":"invite_joined","check":"1234"}"#.to_owned(),
        r#"{"type":"invite_confirm"}"#.to_owned(),
        r#"{"type":"invite_confirm","accept":"yes"}"#.to_owned(),
    ];
    for raw in bad {
        let framed = raw.replacen('{', r#"{"v":3,"#, 1);
        assert_eq!(parse_data_message(&framed), None, "{raw}");
    }
}
