//! Relay messages in both directions and the admission challenge.

use serde_json::Value;

use crate::protocol::{
    ClientMessage, Role, ServerMessage, encode_admit, encode_challenge, encode_hello,
    parse_challenge, parse_client_message, parse_server_message, valid_nonce,
};

#[test]
fn server_messages_round_trip_from_ts_shapes() {
    assert_eq!(
        parse_server_message(r#"{"type":"peer","peerId":null}"#),
        Some(ServerMessage::Peer { peer_id: None })
    );
    assert_eq!(parse_server_message(r#"{"type":"peer","peerId":5}"#), None);
    assert_eq!(
        parse_server_message(r#"{"type":"error","code":"NOPE","message":"x"}"#),
        None
    );
    assert!(
        parse_server_message(r#"{"type":"error","code":"RATE_LIMITED","message":"x"}"#).is_some()
    );
    assert_eq!(parse_server_message("not json"), None);
    assert_eq!(parse_server_message("[]"), None);
}

#[test]
fn hello_announces_protocol_v3() {
    let v: Value = serde_json::from_str(&encode_hello(Role::Baby, "r")).unwrap();
    assert_eq!(v["protocolVersion"], 3);
}

#[test]
fn a_hello_parses_back_and_a_ping_needs_nothing() {
    assert_eq!(
        parse_client_message(r#"{"type":"ping"}"#),
        Some(ClientMessage::Ping)
    );
    assert_eq!(
        parse_client_message(&encode_hello(Role::Baby, "r1")),
        Some(ClientMessage::Hello {
            role: Role::Baby,
            room_id: "r1".into(),
            protocol_version: 3
        })
    );
}

#[test]
fn malformed_client_messages_are_rejected() {
    for raw in [
        r#"{"type":"hello","role":"admin","roomId":"r","protocolVersion":3}"#,
        r#"{"type":"hello","role":"baby","roomId":"","protocolVersion":3}"#,
        r#"{"type":"hello","role":"baby","roomId":"r","protocolVersion":"3"}"#,
        r#"{"type":"signal","roomId":"r"}"#,
        r#"{"type":"signal","roomId":"r","to":"","payload":1}"#,
        "[]",
        "nope",
    ] {
        assert_eq!(parse_client_message(raw), None, "{raw}");
    }
}

#[test]
fn a_signal_without_a_target_is_a_broadcast() {
    assert!(matches!(
        parse_client_message(r#"{"type":"signal","roomId":"r","payload":null}"#),
        Some(ClientMessage::Signal { to: None, .. })
    ));
}

#[test]
fn nonces_are_22_base64url_characters() {
    assert!(valid_nonce("AAAAAAAAAAAAAAAAAAAAAA"));
    assert!(!valid_nonce("short"));
    assert!(!valid_nonce("AAAAAAAAAAAAAAAAAAAAA!"));
}

#[test]
fn a_challenge_round_trips_and_only_a_challenge_parses() {
    let nonce = "AAAAAAAAAAAAAAAAAAAAAA";
    assert_eq!(
        parse_challenge(&encode_challenge(nonce)).as_deref(),
        Some(nonce)
    );
    assert_eq!(parse_challenge(r#"{"type":"challenge","nonce":"x"}"#), None);
    assert_eq!(parse_challenge(r#"{"type":"pong"}"#), None);
}

#[test]
fn an_admit_round_trips_and_needs_a_lowercase_mac() {
    let mac = "ab".repeat(32);
    assert_eq!(
        parse_client_message(&encode_admit(Role::Parent, &mac)),
        Some(ClientMessage::Admit {
            role: Role::Parent,
            protocol_version: 3,
            mac
        })
    );
    assert_eq!(
        parse_client_message(&encode_admit(Role::Parent, "AB")),
        None
    );
}

#[test]
fn an_admit_frame_carries_no_room_id() {
    let frame = encode_admit(Role::Baby, &"ab".repeat(32));
    assert!(!frame.contains("roomId"), "{frame}");
    assert_eq!(
        frame,
        format!(
            r#"{{"type":"admit","role":"baby","protocolVersion":3,"mac":"{}"}}"#,
            "ab".repeat(32)
        )
    );
}

#[test]
fn a_welcome_may_omit_the_room_id_but_not_mistype_it() {
    let lan = parse_server_message(r#"{"type":"welcome","clientId":"c"}"#);
    assert!(matches!(
        lan,
        Some(ServerMessage::Welcome { room_id: None, .. })
    ));
    let named = parse_server_message(r#"{"type":"welcome","clientId":"c","roomId":"r"}"#);
    assert!(matches!(
        named,
        Some(ServerMessage::Welcome { room_id: Some(r), .. }) if r == "r"
    ));
    assert_eq!(
        parse_server_message(r#"{"type":"welcome","clientId":"c","roomId":7}"#),
        None
    );
}
