//! Forwarding signals between members of a room.

use super::common::*;

#[test]
fn requires_signal_to_when_more_than_two_peers() {
    let mut h = H::new(RelayConfig {
        max_parents_per_room: 2,
        ..unlimited()
    });
    let room = "r-three";
    for id in 1..=3 {
        h.connect(ConnId(id));
    }
    h.hello(ConnId(1), Role::Baby, room, 2);
    assert_eq!(h.types(ConnId(1)), ["welcome", "members", "peer"]);
    h.hello(ConnId(2), Role::Parent, room, 2);
    assert_eq!(h.types(ConnId(2)), ["welcome", "members", "peer"]);
    assert_eq!(h.types(ConnId(1))[3..], ["members", "peer"]);
    h.hello(ConnId(3), Role::Parent, room, 2);
    assert_eq!(h.types(ConnId(3)), ["welcome", "members", "peer"]);
    assert_eq!(h.types(ConnId(1))[5..], ["members", "peer"]);
    assert_eq!(h.types(ConnId(2))[3..], ["members", "peer"]);

    h.send(
        ConnId(1),
        &json!({"type":"signal","roomId":room,"payload":{"n":1}}).to_string(),
    );
    assert_eq!(h.last(ConnId(1))["code"], "SIGNAL_TARGET_REQUIRED");

    let p1 = h.client_id(ConnId(2));
    h.send(
        ConnId(1),
        &json!({"type":"signal","roomId":room,"to":p1,"payload":{"n":2}}).to_string(),
    );
    assert_eq!(h.last(ConnId(2))["type"], "signal");
    assert_eq!(h.last(ConnId(2))["payload"]["n"], 2);
    assert_eq!(h.last(ConnId(2))["from"], h.client_id(ConnId(1)));
}

#[test]
fn relays_signals_between_two_peers_without_a_target() {
    let mut h = H::open();
    h.pair("r");
    h.send(
        ConnId(2),
        r#"{"type":"signal","roomId":"r","payload":{"sdp":"x"}}"#,
    );
    assert_eq!(h.last(ConnId(1))["type"], "signal");
    assert_eq!(h.last(ConnId(1))["payload"]["sdp"], "x");
    assert_eq!(h.last(ConnId(1))["from"], h.client_id(ConnId(2)));
}

#[test]
fn a_sealed_envelope_payload_is_forwarded_untouched_up_to_the_largest_class() {
    // Since the alpha connection model every payload is `{"env": base64url(envelope)}`. The
    // largest class (8 KiB bucket) is 8,235 bytes, 10,980 characters of base64url. The relay does
    // not parse, resize or log it; only the frame cap applies.
    let mut h = H::open();
    h.pair("r");
    let env: String = (0..10_980)
        .map(|i| ["A", "b", "-", "_", "9", "Z"][i % 6])
        .collect();
    let payload = json!({ "env": env });
    h.send(
        ConnId(2),
        &json!({"type":"signal","roomId":"r","payload":payload}).to_string(),
    );
    assert_eq!(h.last(ConnId(1))["payload"], payload);
    assert_eq!(
        h.last(ConnId(1))["payload"]["env"].as_str().unwrap().len(),
        10_980
    );
}

#[test]
fn a_claimed_sender_in_a_signal_is_replaced_by_the_real_client_id() {
    let mut h = H::open();
    h.pair("r");
    h.send(
        ConnId(2),
        r#"{"type":"signal","roomId":"r","from":"forged","payload":{"sdp":"x"}}"#,
    );
    assert_eq!(h.last(ConnId(1))["from"], h.client_id(ConnId(2)));
    assert_ne!(h.last(ConnId(1))["from"], "forged");
}

#[test]
fn signal_errors() {
    let mut h = H::open();
    h.connect(ConnId(1));
    h.connect(ConnId(2));
    h.send(ConnId(1), r#"{"type":"signal","roomId":"r","payload":1}"#);
    assert_eq!(h.last(ConnId(1))["code"], "NOT_JOINED");
    h.hello(ConnId(1), Role::Baby, "r", 2);
    h.hello(ConnId(2), Role::Parent, "r", 2);
    h.send(
        ConnId(1),
        r#"{"type":"signal","roomId":"other","payload":1}"#,
    );
    assert_eq!(h.last(ConnId(1))["message"], "room mismatch");
    h.send(
        ConnId(1),
        r#"{"type":"signal","roomId":"r","to":"nobody","payload":1}"#,
    );
    assert_eq!(h.last(ConnId(1))["message"], "unknown signal target");
    let own = h.client_id(ConnId(1));
    h.send(
        ConnId(1),
        &json!({"type":"signal","roomId":"r","to":own,"payload":1}).to_string(),
    );
    assert_eq!(h.last(ConnId(1))["message"], "unknown signal target");
}

#[test]
fn signal_to_an_empty_room_peer_is_dropped_silently() {
    let mut h = H::open();
    h.seat(ConnId(1), Role::Baby, "r");
    let before = h.types(ConnId(1)).len();
    h.send(ConnId(1), r#"{"type":"signal","roomId":"r","payload":1}"#);
    assert_eq!(h.types(ConnId(1)).len(), before);
}
