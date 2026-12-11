//! Admission (ADR-021 section 1): the nonce challenge on relays that require it, answered
//! without a room id (`gs-relay-admit/2`).

use super::common::*;

/// Registration labels of the pairings in the multi-key tests; they never reach a frame.
const HANDLES: [&str; 5] = [
    "pairing-a",
    "pairing-b",
    "pairing-c",
    "pairing-d",
    "pairing-e",
];

fn key(n: u8) -> AdmissionKey {
    derive_admission_key(&[n; 32])
}

/// A Required relay holding the keys `key(1)` to `key(count)` under [`HANDLES`].
fn with_keys(count: usize) -> H {
    let mut h = H::new(RelayConfig {
        admission: Admission::Required,
        ..unlimited()
    });
    for (n, handle) in (1u8..).zip(HANDLES).take(count) {
        h.relay.set_admission_key(handle, key(n)).unwrap();
    }
    h
}

fn members_of(h: &H, id: ConnId) -> usize {
    let members = h.inbox[&id]
        .iter()
        .rfind(|m| m["type"] == "members")
        .unwrap();
    members["peers"].as_array().unwrap().len()
}

#[test]
fn open_relays_do_not_send_a_challenge_and_refuse_admit() {
    let mut h = H::open();
    h.connect(ConnId(1));
    assert!(h.inbox.is_empty());
    h.send(ConnId(1), &admit_frame(Role::Baby, &"0".repeat(64)));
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
    h.admit(ConnId(1), Role::Parent, &derive_admission_key(&PSK));
    assert_eq!(
        h.types(ConnId(1)),
        ["challenge", "welcome", "members", "peer"]
    );
    assert!(h.logs.contains(&LogEvent::Admitted));
}

#[test]
fn a_wrong_key_fails_and_closes() {
    let mut h = H::challenged();
    h.admit(ConnId(1), Role::Parent, &derive_admission_key(&[1; 32]));
    assert_eq!(h.last(ConnId(1))["code"], "ADMISSION_FAILED");
    assert_eq!(h.closed[&ConnId(1)], CloseReason::AdmissionFailed);
    assert_eq!(h.relay.room_count(), 0);
}

#[test]
fn a_replayed_first_message_fails_on_a_new_nonce_and_cannot_take_the_parent_slot() {
    let mut h = H::required();
    h.admit_new(ConnId(0), Role::Baby, &derive_admission_key(&PSK));
    assert!(h.joined(ConnId(0)));

    h.connect(ConnId(1));
    let mac = h.answer(ConnId(1), Role::Parent, &derive_admission_key(&PSK));
    let first = admit_frame(Role::Parent, &mac);
    h.send(ConnId(1), &first);
    assert!(h.joined(ConnId(1)));
    h.close(ConnId(1));
    assert_eq!(h.relay.room_count(), 1, "the baby is still in the room");

    // An eavesdropper replays the captured message on its own connection.
    h.connect(ConnId(2));
    assert_ne!(h.nonce_of(ConnId(1)), h.nonce_of(ConnId(2)));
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
    let right = h.answer(ConnId(1), Role::Baby, &derive_admission_key(&PSK));
    // Wrong role first: the nonce is spent, so the right answer afterwards cannot rescue it.
    let wrong = h.answer(ConnId(1), Role::Parent, &derive_admission_key(&PSK));
    h.send(ConnId(1), &admit_frame(Role::Baby, &wrong));
    assert_eq!(h.closed[&ConnId(1)], CloseReason::AdmissionFailed);
    h.send(ConnId(1), &admit_frame(Role::Baby, &right));
    assert!(!h.joined(ConnId(1)));
}

#[test]
fn the_answer_is_bound_to_the_role() {
    let mut h = H::challenged();
    let parent_mac = h.answer(ConnId(1), Role::Parent, &derive_admission_key(&PSK));
    h.send(ConnId(1), &admit_frame(Role::Baby, &parent_mac));
    assert_eq!(h.last(ConnId(1))["code"], "ADMISSION_FAILED");
}

#[test]
fn a_relay_without_a_registered_key_admits_nobody() {
    let mut h = with_keys(0);
    h.admit_new(ConnId(1), Role::Parent, &derive_admission_key(&PSK));
    assert_eq!(h.last(ConnId(1))["code"], "ADMISSION_FAILED");
    assert_eq!(h.closed[&ConnId(1)], CloseReason::AdmissionFailed);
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
    h.admit(ConnId(1), Role::Baby, &derive_admission_key(&PSK));
    h.tick(5_000);
    h.relay.on_pong(ConnId(1));
    assert!(h.closed.is_empty());
}

#[test]
fn unauthenticated_sockets_cannot_signal() {
    let mut h = H::challenged();
    h.send(ConnId(1), &json!({"type":"signal","payload":1}).to_string());
    assert_eq!(h.last(ConnId(1))["code"], "NOT_JOINED");
}

#[test]
fn only_a_verified_admit_counts_as_admitted() {
    let mut h = H::challenged();
    assert!(!h.relay.is_admitted(ConnId(1)));
    h.send(ConnId(1), &json!({"type":"signal","payload":1}).to_string());
    assert!(
        !h.relay.is_admitted(ConnId(1)),
        "an error frame is not an admit"
    );
    assert!(!h.relay.is_admitted(ConnId(99)));
    let mut h = H::required();
    h.admit_new(ConnId(1), Role::Baby, &derive_admission_key(&PSK));
    assert!(h.relay.is_admitted(ConnId(1)));
}

#[test]
fn no_frame_of_a_required_relay_carries_a_room_id_or_the_handle() {
    let mut h = H::required();
    h.admit_new(ConnId(1), Role::Baby, &derive_admission_key(&PSK));
    h.admit_new(ConnId(2), Role::Parent, &derive_admission_key(&PSK));
    // A sealed envelope each way, sent the way a LAN client sends it: no room id.
    let signal = json!({"type":"signal","payload":{"env":"sealed"}}).to_string();
    h.send(ConnId(2), &signal);
    h.send(ConnId(1), &signal);
    assert_eq!(h.last(ConnId(1))["type"], "signal");
    assert_eq!(h.last(ConnId(2))["type"], "signal");
    h.close(ConnId(2));

    assert!(h.wire.len() >= 8, "{:?}", h.wire);
    for frame in &h.wire {
        assert!(!frame.contains("roomId"), "room id in {frame}");
        assert!(!frame.contains(ROOM_V3), "handle in {frame}");
    }
    assert!(h.joined(ConnId(1)) && h.joined(ConnId(2)));
}

#[test]
fn an_open_relay_still_names_the_room_in_welcome() {
    let mut h = H::open();
    h.seat(ConnId(1), Role::Baby, ROOM_V3);
    assert_eq!(h.first(ConnId(1))["roomId"], ROOM_V3);
}

#[test]
fn a_signal_needs_a_room_id_on_an_open_relay_only() {
    let mut h = H::open();
    h.pair(ROOM_V3);
    h.send(
        ConnId(1),
        &json!({"type":"signal","payload":{"n":1}}).to_string(),
    );
    assert_eq!(h.last(ConnId(1))["code"], "INVALID_MESSAGE");
    assert_eq!(h.last(ConnId(1))["message"], "room mismatch");
}

#[test]
fn four_keys_are_registered_and_each_admits_into_its_own_pairing() {
    let mut h = with_keys(4);
    // Registration order must not matter: the last key matches as well as the first.
    h.admit_new(ConnId(1), Role::Baby, &key(1));
    h.admit_new(ConnId(2), Role::Baby, &key(4));
    h.admit_new(ConnId(3), Role::Parent, &key(4));
    h.admit_new(ConnId(4), Role::Parent, &key(2));
    assert_eq!(h.relay.room_count(), 3);
    assert_eq!(members_of(&h, ConnId(2)), 2, "baby 4 sees parent 4");
    assert_eq!(members_of(&h, ConnId(3)), 2);
    assert_eq!(members_of(&h, ConnId(1)), 1, "baby 1 stays alone");
    assert_eq!(members_of(&h, ConnId(4)), 1, "parent 2 stays alone");
}

#[test]
fn a_fifth_key_is_refused_until_one_is_removed() {
    let mut h = with_keys(4);
    assert!(h.relay.set_admission_key(HANDLES[4], key(5)).is_err());
    h.admit_new(ConnId(1), Role::Baby, &key(5));
    assert_eq!(h.last(ConnId(1))["code"], "ADMISSION_FAILED", "not stored");
    assert!(
        h.relay.set_admission_key(HANDLES[0], key(9)).is_ok(),
        "replacing a registered handle is not a fifth key"
    );
    let _ = h.relay.remove_admission_key(HANDLES[1]);
    assert!(h.relay.set_admission_key(HANDLES[4], key(5)).is_ok());
}

#[test]
fn the_default_limit_of_a_required_relay_is_four_keys() {
    assert_eq!(RelayConfig::default().max_admission_keys, 4);
}

#[test]
fn the_newest_parent_replaces_the_old_parent_socket() {
    let mut h = H::required();
    let k = derive_admission_key(&PSK);
    h.admit_new(ConnId(1), Role::Baby, &k);
    h.admit_new(ConnId(2), Role::Parent, &k);
    assert!(h.closed.is_empty());

    h.admit_new(ConnId(3), Role::Parent, &k);
    assert_eq!(h.closed[&ConnId(2)], CloseReason::Replaced);
    assert!(!h.closed.contains_key(&ConnId(3)));
    assert!(h.joined(ConnId(3)));
    assert_eq!(h.relay.conn_count(), 2);
    let members = h.last(ConnId(1));
    assert_eq!(members["type"], "peer", "the baby learns the new parent");
    assert_eq!(members_of(&h, ConnId(1)), 2, "baby and the new parent");
    assert_eq!(h.last(ConnId(3))["peerId"], h.client_id(ConnId(1)));
}

#[test]
fn a_parent_replaces_a_parent_that_was_alone_in_the_room() {
    let mut h = H::required();
    let k = derive_admission_key(&PSK);
    h.admit_new(ConnId(1), Role::Parent, &k);
    h.admit_new(ConnId(2), Role::Parent, &k);
    assert_eq!(h.closed[&ConnId(1)], CloseReason::Replaced);
    assert_eq!(h.relay.room_count(), 1);
    assert!(h.joined(ConnId(2)));
}

#[test]
fn a_second_baby_is_still_refused_on_a_required_relay() {
    let mut h = H::required();
    let k = derive_admission_key(&PSK);
    h.admit_new(ConnId(1), Role::Baby, &k);
    h.admit_new(ConnId(2), Role::Baby, &k);
    assert_eq!(h.closed[&ConnId(2)], CloseReason::BabyTaken);
    assert!(!h.closed.contains_key(&ConnId(1)));
}

#[test]
fn an_open_relay_keeps_refusing_a_second_parent() {
    let mut h = H::open();
    h.pair(ROOM_V3);
    h.seat(ConnId(3), Role::Parent, ROOM_V3);
    h.assert_refused(ConnId(3), "PARENT_CAP", CloseReason::ParentCap);
    assert!(!h.closed.contains_key(&ConnId(2)));
}

#[test]
fn removing_a_key_closes_the_sockets_admitted_under_it_and_only_those() {
    let mut h = with_keys(2);
    h.admit_new(ConnId(1), Role::Baby, &key(1));
    h.admit_new(ConnId(2), Role::Parent, &key(1));
    h.admit_new(ConnId(3), Role::Baby, &key(2));
    assert!(h.joined(ConnId(1)) && h.joined(ConnId(3)));

    let fx = h.relay.remove_admission_key(HANDLES[0]);
    h.apply(fx);

    assert!(h.closed.contains_key(&ConnId(1)));
    assert!(h.closed.contains_key(&ConnId(2)));
    assert!(!h.closed.contains_key(&ConnId(3)));
    assert!(h.joined(ConnId(3)));
}
