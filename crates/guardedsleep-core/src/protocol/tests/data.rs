//! DataChannel messages: versioning, the round trip of every kind and strict validation.

use super::common::parse;
use crate::invite::InviteMailbox;
use crate::pairing::ParentSecret;
use crate::protocol::data::MAX_DATA_MESSAGE_BYTES;
use crate::protocol::{
    CandidateType, DataMessage, DeviceStatus, Dnd, NetworkType, NoiseEventRef, OtherParent, Ringer,
    TalkAudible, TalkStatus, Talker, UnitWarning, encode_data_message, parse_data_message,
    parse_data_message_v2_legacy,
};

fn assert_round_trips(messages: Vec<DataMessage>) {
    for m in messages {
        assert_eq!(parse_data_message(&encode_data_message(&m)), Some(m));
    }
}

#[test]
fn data_messages_require_protocol_version() {
    assert!(parse(r#"{"type":"listen","v":3,"enabled":true}"#).is_some());
    assert!(parse(r#"{"type":"listen","v":2,"enabled":true}"#).is_none());
    assert!(parse(r#"{"type":"listen","enabled":true}"#).is_none());
    assert!(parse(r#"{"type":"heartbeat","v":3,"t":1,"seq":1,"rms":1.5}"#).is_none());
}

#[test]
fn legacy_parser_is_v2_only_and_knows_only_v2_kinds() {
    assert!(parse_data_message_v2_legacy(r#"{"type":"listen","v":2,"enabled":true}"#).is_some());
    assert!(parse_data_message_v2_legacy(r#"{"type":"listen","v":3,"enabled":true}"#).is_none());
    assert!(parse_data_message_v2_legacy(r#"{"type":"stop_notice","v":2}"#).is_none());
    assert!(parse_data_message_v2_legacy(r#"{"type":"quiet_request","v":2}"#).is_none());
    assert!(parse(r#"{"type":"stop_notice","v":3}"#).is_some());
}

#[test]
fn heartbeat_encoding_matches_json_stringify() {
    let s = encode_data_message(&DataMessage::Heartbeat {
        t: 1_700_000_000_000.0,
        seq: 3,
        battery: None,
        rms: Some(0.25),
        loud: false,
        active: false,
        ack: None,
        ack_hold_ms: None,
    });
    assert_eq!(
        s,
        r#"{"type":"heartbeat","v":3,"t":1700000000000,"seq":3,"rms":0.25}"#
    );
}

#[test]
fn pairing_messages_round_trip() {
    assert_round_trips(vec![
        DataMessage::ParentPin {
            secret: ParentSecret {
                bytes: (0..32).collect(),
            },
            name: "Pixel 8".into(),
            check: Some("0427".into()),
        },
        DataMessage::PinAck {
            name: String::new(),
        },
        DataMessage::BabyProof {
            mac: "5a".repeat(32),
            name: String::new(),
        },
        DataMessage::ParentProof {
            mac: "0f".repeat(32),
            name: String::new(),
        },
        DataMessage::Mailboxes {
            mailboxes: vec![InviteMailbox {
                kind: crate::mailbox::MailboxKind::Relay,
                url: "wss://relay.example".into(),
            }],
        },
    ]);
}

#[test]
fn monitoring_messages_round_trip() {
    assert_round_trips(vec![
        DataMessage::Heartbeat {
            t: 5.0,
            seq: 2,
            battery: None,
            rms: None,
            loud: false,
            active: false,
            ack: None,
            ack_hold_ms: None,
        },
        DataMessage::Heartbeat {
            t: 6.0,
            seq: 3,
            battery: None,
            rms: Some(0.5),
            loud: true,
            active: true,
            ack: Some(7),
            ack_hold_ms: Some(120),
        },
        DataMessage::Listen { enabled: true },
        DataMessage::NoiseAlert {
            rms: 0.5,
            t: 9.0,
            probe: true,
            event: Some(NoiseEventRef { nonce: 7, seq: 2 }),
            reopen: None,
        },
        DataMessage::NoiseAlert {
            rms: 0.5,
            t: 9.0,
            probe: false,
            event: Some(NoiseEventRef { nonce: 7, seq: 2 }),
            reopen: Some(true),
        },
        DataMessage::ProbeTest { t: 3.0 },
        DataMessage::PairProof {
            mac: "a".repeat(64),
        },
        DataMessage::OpenSettings,
        DataMessage::MissedEvents {
            count: 4,
            max_rms: 0.75,
            complete: false,
            down_ms: 90_000,
        },
        DataMessage::QuietRequest,
        DataMessage::StopNotice,
    ]);
}

#[test]
fn device_status_messages_round_trip() {
    assert_round_trips(vec![
        DataMessage::DeviceStatus(DeviceStatus {
            battery_pct: Some(85),
            charging: Some(true),
            ringer: Some(Ringer::Silent),
            dnd: Some(Dnd::AlarmsOnly),
            alarms_allowed: Some(true),
            dnd_access: Some(false),
            quiet_active: Some(true),
            next_alarm_min: Some(1440),
            mic_silent: Some(false),
            noise_threshold: Some(0.12),
            noise_hold_ms: None,
            noise_window_ms: None,
            unit_warnings: vec![UnitWarning::PageHidden, UnitWarning::MicPermissionLost],
            talk: Some(TalkStatus::On),
            talker: Some(Talker::You),
            noise_paused: Some(true),
            talk_retry_in_ms: Some(10_000),
            talk_audible: Some(TalkAudible::Ok),
            other_parent: Some(OtherParent::Absent),
            other_parent_gate: Some(crate::protocol::GateRelation::Same),
            send_leak_kbps: Some(40),
            local_candidate: Some(CandidateType::Srflx),
            network: Some(NetworkType::Wifi),
            no_sound: Some(true),
            manager: Some(true),
            manage_changes: Some(2),
        }),
        DataMessage::DeviceStatus(DeviceStatus::default()),
    ]);
}

#[test]
fn missed_events_are_strictly_validated() {
    let p = |body: &str| parse(&format!(r#"{{"type":"missed_events","v":3,{body}}}"#));
    assert!(p(r#""count":2,"max_rms":0.5,"complete":true,"down_ms":10"#).is_some());
    assert!(p(r#""count":-2,"max_rms":0.5,"complete":true,"down_ms":10"#).is_none());
    assert!(p(r#""count":2,"max_rms":1.5,"complete":true,"down_ms":10"#).is_none());
    assert!(p(r#""count":2,"max_rms":0.5,"complete":"y","down_ms":10"#).is_none());
    assert!(p(r#""count":2,"max_rms":0.5,"complete":true"#).is_none());
    assert!(p(r#""count":5000000000,"max_rms":0.5,"complete":true,"down_ms":1"#).is_none());
}

#[test]
fn noise_alert_rms_is_clamped_to_the_unit_interval() {
    let rms = |r: &str| match parse(&format!(
        r#"{{"type":"noise_alert","v":3,"rms":{r},"t":1}}"#
    )) {
        Some(DataMessage::NoiseAlert { rms, .. }) => rms,
        other => panic!("{other:?}"),
    };
    assert_eq!(rms("7.5"), 1.0);
    assert_eq!(rms("-3"), 0.0);
    assert_eq!(rms("0.4"), 0.4);
}

#[test]
fn heartbeat_active_is_encoded_only_when_true_and_absent_parses_as_false() {
    let beat = |active| DataMessage::Heartbeat {
        t: 1.0,
        seq: 1,
        battery: None,
        rms: None,
        loud: false,
        active,
        ack: None,
        ack_hold_ms: None,
    };
    assert_eq!(
        encode_data_message(&beat(true)),
        r#"{"type":"heartbeat","v":3,"t":1,"seq":1,"active":true}"#
    );
    assert_eq!(
        encode_data_message(&beat(false)),
        r#"{"type":"heartbeat","v":3,"t":1,"seq":1}"#
    );
    assert_eq!(
        parse(r#"{"type":"heartbeat","v":3,"t":1,"seq":1}"#),
        Some(beat(false))
    );
    assert_eq!(
        parse(r#"{"type":"heartbeat","v":3,"t":1,"seq":1,"active":true}"#),
        Some(beat(true))
    );
    assert!(parse(r#"{"type":"heartbeat","v":3,"t":1,"seq":1,"active":"yes"}"#).is_none());
}

// Wire level only; the hub rules (claim, forward, expiry, rejoin) are slices 7.2 and 1.5.
#[test]
fn multi_parent_messages_are_known_and_survive_a_round_trip() {
    for raw in [
        r#"{"type":"noise_ack","v":3,"event":{"nonce":7,"seq":2}}"#,
        r#"{"type":"reopen_join","v":3}"#,
        r#"{"type":"noise_acked_elsewhere","v":3,"event":{"nonce":7,"seq":2},"since":61000}"#,
        r#"{"type":"noise_ack_result","v":3,"event":{"nonce":7,"seq":2},"delivered":true}"#,
        r#"{"type":"noise_ack_result","v":3,"event":{"nonce":7,"seq":2},"delivered":false,"nobody_else":true}"#,
        r#"{"type":"noise_claim_ended","v":3,"event":{"nonce":7,"seq":2}}"#,
    ] {
        let m = parse(raw).unwrap_or_else(|| panic!("unknown message: {raw}"));
        assert_eq!(parse_data_message(&encode_data_message(&m)), Some(m));
    }
}

#[test]
fn a_forwarded_claim_needs_its_claim_time() {
    assert!(
        parse(r#"{"type":"noise_acked_elsewhere","v":3,"event":{"nonce":7,"seq":2}}"#).is_none()
    );
}

#[test]
fn a_claim_without_a_well_formed_event_is_unknown() {
    for raw in [
        r#"{"type":"noise_ack","v":3}"#,
        r#"{"type":"noise_ack","v":3,"event":{"nonce":-1,"seq":2}}"#,
        r#"{"type":"noise_acked_elsewhere","v":3,"event":"x"}"#,
        r#"{"type":"noise_ack_result","v":3,"event":{"nonce":7,"seq":2}}"#,
        r#"{"type":"noise_ack_result","v":3,"event":{"nonce":7,"seq":2},"delivered":"yes"}"#,
        r#"{"type":"noise_ack_result","v":3,"event":{"nonce":7,"seq":2},"delivered":false,"nobody_else":"yes"}"#,
        r#"{"type":"noise_claim_ended","v":3}"#,
    ] {
        assert!(parse(raw).is_none(), "accepted: {raw}");
    }
}

/// A status word survives a round trip when known and is dropped, with the rest kept, when not.
fn assert_status_word(field: &str, known: &[&str]) {
    for word in known {
        let raw = format!(r#"{{"type":"device_status","v":3,"{field}":"{word}"}}"#);
        let m = parse(&raw).expect("status parses");
        assert!(
            encode_data_message(&m).contains(&format!(r#""{field}":"{word}""#)),
            "{field} {word} lost"
        );
    }
    let bad = parse(&format!(
        r#"{{"type":"device_status","v":3,"{field}":"x"}}"#
    ))
    .expect("status parses");
    assert!(!encode_data_message(&bad).contains(field));
}

#[test]
fn the_status_carries_the_other_parent_for_its_recipient() {
    assert_status_word("other_parent", &["none", "connected", "absent"]);
}

// spec: link-supervision/round-trip-time-without-synchronised-clocks
#[test]
fn heartbeat_ack_fields_are_parsed_encoded_and_optional() {
    let with = parse(r#"{"type":"heartbeat","v":3,"t":1,"seq":4,"ack":9,"ack_hold_ms":250}"#);
    let Some(DataMessage::Heartbeat {
        ack, ack_hold_ms, ..
    }) = with
    else {
        panic!("{with:?}");
    };
    assert_eq!((ack, ack_hold_ms), (Some(9), Some(250)));
    let without = parse(r#"{"type":"heartbeat","v":3,"t":1,"seq":4}"#);
    assert!(matches!(
        without,
        Some(DataMessage::Heartbeat {
            ack: None,
            ack_hold_ms: None,
            ..
        })
    ));
    let encoded = encode_data_message(&DataMessage::Heartbeat {
        t: 1.0,
        seq: 4,
        battery: None,
        rms: None,
        loud: false,
        active: false,
        ack: Some(9),
        ack_hold_ms: Some(250),
    });
    assert_eq!(
        encoded,
        r#"{"type":"heartbeat","v":3,"t":1,"seq":4,"ack":9,"ack_hold_ms":250}"#
    );
}

#[test]
fn the_status_carries_the_manager_flag_and_the_count_of_changes() {
    let m = parse(r#"{"type":"device_status","v":3,"manager":true,"manage_changes":2}"#)
        .expect("status parses");
    let wire = encode_data_message(&m);
    assert!(wire.contains(r#""manager":true"#) && wire.contains(r#""manage_changes":2"#));
}

// spec: parent-invite/mum-invites-from-her-own-phone
#[test]
fn the_invite_text_shows_only_its_length_in_debug_output() {
    let text = crate::protocol::InviteText("gsinvite-secret".into());
    assert_eq!(format!("{text:?}"), "InviteText(<15 bytes>)");
}

// spec: link-supervision/message-shape-and-golden-vectors
#[test]
fn a_set_noise_gate_message_with_one_or_both_fields_parses() {
    for text in [
        r#"{"type":"set_noise_gate","v":3,"threshold":0.0316,"hold_ms":10000}"#,
        r#"{"type":"set_noise_gate","v":3,"threshold":0.0316}"#,
        r#"{"type":"set_noise_gate","v":3,"hold_ms":3000}"#,
    ] {
        assert!(parse_data_message(text).is_some(), "{text}");
    }
}

#[test]
fn a_set_noise_gate_message_encodes_its_present_fields() {
    let msg = DataMessage::SetNoiseGate {
        threshold: Some(0.0316),
        hold_ms: None,
        window_ms: None,
    };
    let v: serde_json::Value = serde_json::from_str(&encode_data_message(&msg)).unwrap();
    assert_eq!(v["type"], "set_noise_gate");
    assert_eq!(v["threshold"], 0.0316);
    assert!(v.get("hold_ms").is_none());
}

// spec: link-supervision/message-shape-and-golden-vectors
#[test]
fn a_set_noise_gate_message_that_is_empty_or_out_of_range_is_no_request() {
    for text in [
        r#"{"type":"set_noise_gate","v":3}"#,
        r#"{"type":"set_noise_gate","v":3,"threshold":1e999}"#,
        r#"{"type":"set_noise_gate","v":3,"threshold":0.0014}"#,
        r#"{"type":"set_noise_gate","v":3,"hold_ms":15001}"#,
        r#"{"type":"set_noise_gate","v":3,"hold_ms":"3000"}"#,
    ] {
        assert!(parse_data_message(text).is_none(), "{text}");
    }
}

// spec: audio-monitoring/slider-end-converted-for-the-wire
#[test]
fn the_most_sensitive_slider_end_as_a_wire_threshold_is_accepted() {
    // -55 dBFS as the clients send it: the web rounds to 4 decimals, Android widens a Float.
    for threshold in ["0.0018", "0.0017782793939113617"] {
        let text = format!(r#"{{"type":"set_noise_gate","v":3,"threshold":{threshold}}}"#);
        assert!(parse_data_message(&text).is_some(), "{text}");
    }
}

// spec: audio-monitoring/oversized-message
#[test]
fn a_frame_of_exactly_the_message_bound_parses_and_one_byte_more_is_dropped() {
    let frame = |len: usize| {
        let head = r#"{"type":"set_noise_gate","v":3,"threshold":0.0316,"future":""#;
        let tail = r#""}"#;
        let padding = "a".repeat(len - head.len() - tail.len());
        format!("{head}{padding}{tail}")
    };
    assert_eq!(MAX_DATA_MESSAGE_BYTES, 16_384, "the bound is 16 KiB");
    let at_bound = frame(MAX_DATA_MESSAGE_BYTES);
    assert_eq!(at_bound.len(), MAX_DATA_MESSAGE_BYTES);
    assert!(parse_data_message(&at_bound).is_some());
    assert!(parse_data_message(&frame(MAX_DATA_MESSAGE_BYTES + 1)).is_none());
}

// spec: audio-monitoring/oversized-message
#[test]
fn a_frame_far_over_the_message_bound_does_not_parse() {
    let text = format!(
        r#"{{"type":"set_noise_gate","v":3,"threshold":0.0316,"future":"{}"}}"#,
        "a".repeat(64 * 1024)
    );
    assert!(parse_data_message(&text).is_none());
}

#[test]
fn the_status_carries_the_relation_of_the_other_parents_gate() {
    assert_status_word(
        "other_parent_gate",
        &["more_sensitive", "same", "less_sensitive"],
    );
}

// spec: link-supervision/wrong-marker-type-rejected
#[test]
fn a_noise_alert_with_a_reopen_marker_of_the_wrong_type_is_rejected() {
    let alert = |reopen: &str| {
        parse(&format!(
            r#"{{"type":"noise_alert","v":3,"rms":0.5,"t":1,"reopen":{reopen}}}"#
        ))
    };
    assert!(alert(r#""yes""#).is_none());
    assert!(alert("1").is_none());
    assert!(alert("null").is_none());
}
