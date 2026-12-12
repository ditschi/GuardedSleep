//! Tests of the invite messages.

use super::*;
use crate::protocol::data::{encode_data_message, parse_data_message};

fn round_trip(m: &DataMessage) -> Option<DataMessage> {
    parse_data_message(&encode_data_message(m))
}

#[test]
fn the_seven_invite_messages_round_trip() {
    let all = [
        DataMessage::InviteRequest,
        DataMessage::InviteOffer {
            invite: r#"{"v":4}"#.into(),
        },
        DataMessage::InviteRefused {
            reason: InviteRefusal::Busy,
        },
        DataMessage::InviteCancel,
        DataMessage::InviteDeclined,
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
        InviteRefusal::Unnamed,
        InviteRefusal::Unsupported,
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

mod properties {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn a_joined_message_with_four_digits_round_trips(
            name in "[A-Za-z0-9 ']{1,40}",
            check in "[0-9]{4}",
        ) {
            let m = DataMessage::InviteJoined {
                device_name: clean_device_name(&name),
                check,
            };
            prop_assert_eq!(round_trip(&m), Some(m));
        }

        #[test]
        fn a_joined_message_with_any_other_check_is_dropped(
            check in "\\PC{0,8}".prop_filter("not a four digit code", |c| !is_check_code(c)),
        ) {
            let raw = serde_json::json!({
                "type": "invite_joined", "v": 3, "device_name": "a", "check": check,
            })
            .to_string();
            prop_assert_eq!(parse_data_message(&raw), None);
        }

        #[test]
        fn an_offer_round_trips_only_within_the_invite_size(invite in "\\PC{0,400}") {
            let m = DataMessage::InviteOffer { invite: invite.clone() };
            let got = round_trip(&m);
            if invite.is_empty() || invite.len() > MAX_INVITE_BYTES {
                prop_assert_eq!(got, None);
            } else {
                prop_assert_eq!(got, Some(m));
            }
        }

        #[test]
        fn no_text_makes_the_invite_parser_panic(raw in "\\PC{0,200}") {
            let _ = parse_data_message(&raw);
        }
    }
}
