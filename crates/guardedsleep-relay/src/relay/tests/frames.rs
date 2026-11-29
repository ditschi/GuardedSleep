//! Frame handling: ping, garbage, size, unknown connections and the defaults.

use super::common::*;

#[test]
fn the_defaults_are_the_numbers_of_the_signaling_relay_spec() {
    let c = RelayConfig::default();
    assert_eq!(c.hello_timeout_ms, 30_000);
    assert_eq!(c.ping_interval_ms, 10_000);
    assert_eq!(c.admission_timeout_ms, 5_000);
    assert_eq!(c.max_frame_bytes, 64 * 1024);
    assert_eq!(c.hello_rate_per_min, 20);
    assert_eq!(c.new_room_rate_per_min, 10);
    assert_eq!(c.max_parents_per_room, 1);
    assert_eq!(c.max_connections_per_client, 16);
    assert_eq!(c.frame_rate_unjoined_per_min, 120);
    assert_eq!(c.frame_rate_per_min, 600);
}

#[test]
fn answers_ping_with_pong() {
    let mut h = H::open();
    h.connect(1);
    h.send(1, PING);
    assert_eq!(h.types(1), ["pong"]);
}

#[test]
fn rejects_garbage_with_bad_json_and_keeps_the_connection() {
    let mut h = H::open();
    h.connect(1);
    h.send(1, "not json");
    h.send(
        1,
        r#"{"type":"hello","role":"admin","roomId":"r","protocolVersion":2}"#,
    );
    assert_eq!(
        h.inbox[&1]
            .iter()
            .filter(|m| m["code"] == "BAD_JSON")
            .count(),
        2
    );
    assert!(h.closed.is_empty());
}

#[test]
fn invalid_utf8_is_bad_json() {
    let mut h = H::open();
    h.connect(1);
    let fx = h.relay.on_frame(ConnId(1), &[0xff, 0xfe], 0);
    h.apply(fx);
    assert_eq!(h.first(1)["code"], "BAD_JSON");
}

#[test]
fn oversized_frames_close_the_connection() {
    let mut h = H::new(RelayConfig {
        max_frame_bytes: 32,
        ..RelayConfig::default()
    });
    h.connect(1);
    h.send(1, &"x".repeat(33));
    assert_eq!(h.closed[&1], CloseReason::TooLarge);
    assert_eq!(h.closed[&1].code(), 1009);
    h.connect(2);
    h.send(2, PING);
    assert_eq!(h.types(2), ["pong"]);
}

#[test]
fn frames_for_unknown_connections_are_ignored() {
    let mut h = H::open();
    h.send(9, PING);
    h.close(9);
    h.relay.on_pong(ConnId(9));
    assert!(h.inbox.is_empty());
}

#[test]
fn logs_carry_no_identifiers() {
    let mut h = H::open();
    h.connect(1);
    h.hello(1, "baby", ROOM_V3, 3);
    h.close(1);
    let text: String = h
        .logs
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join("|");
    assert_eq!(text, "connected|joined as baby|left");
}
