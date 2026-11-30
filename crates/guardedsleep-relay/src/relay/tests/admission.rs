//! Admission (ADR-021 section 1): the nonce challenge on relays that require it.

use super::common::*;

#[test]
fn open_relays_do_not_send_a_challenge_and_refuse_admit() {
    let mut h = H::open();
    h.connect(ConnId(1));
    assert!(h.inbox.is_empty());
    h.send(
        ConnId(1),
        &admit_frame(Role::Baby, ROOM_V3, &"0".repeat(64)),
    );
    assert_eq!(h.first(ConnId(1))["code"], "INVALID_MESSAGE");
    assert!(h.closed.is_empty());
}

#[test]
fn required_relays_challenge_every_joiner_with_a_fresh_nonce() {
    let mut h = H::challenged();
    h.connect(ConnId(2));
    assert_ne!(h.nonce_of(ConnId(1)), h.nonce_of(ConnId(2)));
    assert!(guardedsleep_core::protocol::valid_nonce(
        &h.nonce_of(ConnId(1))
    ));
}

#[test]
fn a_valid_answer_takes_the_slot_only_after_verification() {
    let mut h = H::challenged();
    assert_eq!(h.relay.room_count(), 0, "connecting alone takes no slot");
    h.admit(
        ConnId(1),
        Role::Parent,
        ROOM_V3,
        &derive_admission_key(&PSK),
    );
    assert_eq!(
        h.types(ConnId(1)),
        ["challenge", "welcome", "members", "peer"]
    );
    assert!(h.logs.contains(&LogEvent::Admitted));
}

#[test]
fn a_wrong_key_fails_and_closes() {
    let mut h = H::challenged();
    h.admit(
        ConnId(1),
        Role::Parent,
        ROOM_V3,
        &derive_admission_key(&[1; 32]),
    );
    assert_eq!(h.last(ConnId(1))["code"], "ADMISSION_FAILED");
    assert_eq!(h.closed[&ConnId(1)], CloseReason::AdmissionFailed);
    assert_eq!(h.relay.room_count(), 0);
}

#[test]
fn a_replayed_first_message_fails_and_cannot_take_the_parent_slot() {
    let mut h = H::required();
    h.connect(ConnId(0));
    h.admit(ConnId(0), Role::Baby, ROOM_V3, &derive_admission_key(&PSK));
    assert!(h.joined(ConnId(0)));

    h.connect(ConnId(1));
    let mac = h.answer(
        ConnId(1),
        Role::Parent,
        ROOM_V3,
        &derive_admission_key(&PSK),
    );
    let first = admit_frame(Role::Parent, ROOM_V3, &mac);
    h.send(ConnId(1), &first);
    assert!(h.joined(ConnId(1)));
    h.close(ConnId(1));
    assert_eq!(h.relay.room_count(), 1, "the baby is still in the room");

    // An eavesdropper replays the captured message on its own connection.
    h.connect(ConnId(2));
    h.send(ConnId(2), &first);
    assert_eq!(h.last(ConnId(2))["code"], "ADMISSION_FAILED");
    assert_eq!(h.closed[&ConnId(2)], CloseReason::AdmissionFailed);
    let members = h.last(ConnId(0));
    assert_eq!(members["type"], "members");
    assert_eq!(members["peers"].as_array().unwrap().len(), 1, "baby only");
    assert_eq!(h.relay.room_count(), 1);
}

#[test]
fn a_second_admit_on_the_same_connection_is_refused() {
    let mut h = H::challenged();
    let right = h.answer(ConnId(1), Role::Baby, ROOM_V3, &derive_admission_key(&PSK));
    // Wrong role first: the nonce is spent, so the right answer afterwards cannot rescue it.
    let wrong = h.answer(
        ConnId(1),
        Role::Parent,
        ROOM_V3,
        &derive_admission_key(&PSK),
    );
    h.send(ConnId(1), &admit_frame(Role::Baby, ROOM_V3, &wrong));
    assert_eq!(h.closed[&ConnId(1)], CloseReason::AdmissionFailed);
    h.send(ConnId(1), &admit_frame(Role::Baby, ROOM_V3, &right));
    assert!(!h.joined(ConnId(1)));
}

#[test]
fn the_answer_is_bound_to_role_and_room() {
    let mut h = H::challenged();
    let parent_mac = h.answer(
        ConnId(1),
        Role::Parent,
        ROOM_V3,
        &derive_admission_key(&PSK),
    );
    h.send(ConnId(1), &admit_frame(Role::Baby, ROOM_V3, &parent_mac));
    assert_eq!(h.last(ConnId(1))["code"], "ADMISSION_FAILED");
}

#[test]
fn rooms_without_a_registered_key_admit_nobody() {
    let mut h = H::challenged();
    h.admit(
        ConnId(1),
        Role::Parent,
        "BBBBBBBBBBBBBBBBBBBBBB",
        &derive_admission_key(&PSK),
    );
    assert_eq!(h.last(ConnId(1))["code"], "ADMISSION_FAILED");
}

#[test]
fn hello_is_refused_when_admission_is_required() {
    let mut h = H::challenged();
    h.hello(ConnId(1), Role::Baby, ROOM_V3, 3);
    assert_eq!(h.last(ConnId(1))["code"], "ADMISSION_REQUIRED");
    assert_eq!(h.closed[&ConnId(1)], CloseReason::AdmissionRequired);
    assert_eq!(h.relay.room_count(), 0);
}

#[test]
fn unauthenticated_connections_are_closed_after_five_seconds() {
    let mut h = H::challenged();
    h.tick(4_999);
    assert!(h.closed.is_empty());
    h.tick(1);
    assert_eq!(h.closed[&ConnId(1)], CloseReason::AdmissionTimeout);
    assert_eq!(h.relay.conn_count(), 0);
}

#[test]
fn admitted_connections_survive_the_admission_deadline() {
    let mut h = H::challenged();
    h.admit(ConnId(1), Role::Baby, ROOM_V3, &derive_admission_key(&PSK));
    h.tick(5_000);
    h.relay.on_pong(ConnId(1));
    assert!(h.closed.is_empty());
}

#[test]
fn unauthenticated_sockets_cannot_signal() {
    let mut h = H::challenged();
    h.send(
        ConnId(1),
        &json!({"type":"signal","roomId":ROOM_V3,"payload":1}).to_string(),
    );
    assert_eq!(h.last(ConnId(1))["code"], "NOT_JOINED");
}

#[test]
fn the_admission_key_table_is_bounded() {
    let mut h = H::required();
    for i in 0..15 {
        assert!(
            h.relay
                .set_admission_key(&format!("room-{i}"), derive_admission_key(&PSK))
        );
    }
    assert!(
        !h.relay
            .set_admission_key("one-too-many", derive_admission_key(&PSK))
    );
    assert!(
        h.relay
            .set_admission_key(ROOM_V3, derive_admission_key(&[2; 32])),
        "replacing is fine"
    );
    h.relay.remove_admission_key(ROOM_V3);
    assert!(
        h.relay
            .set_admission_key("one-too-many", derive_admission_key(&PSK))
    );
}
