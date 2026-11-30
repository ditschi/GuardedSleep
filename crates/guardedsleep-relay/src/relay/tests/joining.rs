//! Joining a room: versions, room ids, role caps and what members see.

use super::common::*;

#[test]
fn rejects_second_hello_on_same_connection() {
    let mut h = H::open();
    h.seat(1, "baby", "r1");
    assert_eq!(h.types(1), ["welcome", "members", "peer"]);
    h.hello(1, "parent", "r1", 2);
    assert_eq!(h.last(1)["type"], "error");
    assert_eq!(h.last(1)["code"], "INVALID_MESSAGE");
    assert!(h.closed.is_empty());
}

/// Two members of `role` join `room`; the second is refused with `code` and closed for `reason`.
fn second_of_a_role_is_refused(role: &str, room: &str, code: &str, reason: CloseReason) -> H {
    let mut h = H::open();
    h.seat(1, role, room);
    h.seat(2, role, room);
    h.assert_refused(2, code, reason);
    h
}

#[test]
fn rejects_a_second_baby_in_the_same_room() {
    let h =
        second_of_a_role_is_refused("baby", "r-baby-twice", "BABY_TAKEN", CloseReason::BabyTaken);
    assert_eq!(h.closed[&2].code(), 1008);
    assert_eq!(h.relay.room_count(), 1);
}

#[test]
fn accepts_v2_and_v3_and_pins_a_room_to_the_first_members_version() {
    let mut h = H::open();
    for id in 1..=4 {
        h.connect(id);
    }
    h.hello(1, "baby", ROOM_V3, 3);
    assert!(h.joined(1));
    h.hello(2, "parent", ROOM_V3, 2);
    assert_eq!(h.first(2)["code"], "UNSUPPORTED_PROTOCOL");
    assert_eq!(h.closed[&2], CloseReason::VersionMismatch);
    h.connect(5);
    h.hello(5, "parent", ROOM_V3, 3);
    assert!(h.joined(5));
    h.hello(4, "baby", "r-v4", 4);
    assert_eq!(h.first(4)["code"], "UNSUPPORTED_PROTOCOL");
}

#[test]
fn a_room_is_unpinned_when_it_empties() {
    let mut h = H::open();
    h.seat(1, "baby", ROOM_V3);
    h.close(1);
    h.connect(2);
    h.hello(2, "baby", ROOM_V3, 3);
    assert!(h.joined(2));
}

#[test]
fn requires_22_base64url_chars_for_v3_room_ids() {
    let mut h = H::open();
    h.connect(1);
    h.hello(1, "baby", "short-room", 3);
    assert_eq!(h.first(1)["code"], "INVALID_MESSAGE");
    assert_eq!(h.closed[&1], CloseReason::InvalidRoomId);
    h.connect(2);
    h.hello(2, "baby", "AAAAAAAAAAAAAAAAAAAA+A", 3);
    assert_eq!(h.first(2)["code"], "INVALID_MESSAGE");
}

#[test]
fn defaults_to_one_parent_per_room() {
    second_of_a_role_is_refused("parent", "r-cap", "PARENT_CAP", CloseReason::ParentCap);
}

#[test]
fn allows_one_baby_and_up_to_the_parent_cap() {
    let mut h = H::new(RelayConfig {
        max_parents_per_room: 2,
        ..unlimited()
    });
    for (id, role) in [(1, "baby"), (2, "parent"), (3, "parent"), (4, "parent")] {
        h.connect(id);
        h.hello(id, role, "r", 2);
    }
    assert!(h.joined(1) && h.joined(2) && h.joined(3));
    assert_eq!(h.first(4)["code"], "PARENT_CAP");
}

#[test]
fn empty_rooms_are_deleted() {
    let mut h = H::open();
    h.seat(1, "baby", "r");
    assert_eq!(h.relay.room_count(), 1);
    h.close(1);
    assert_eq!(h.relay.room_count(), 0);
    assert_eq!(h.relay.conn_count(), 0);
}

#[test]
fn leaving_broadcasts_the_remaining_members() {
    let mut h = H::open();
    h.pair("r");
    h.close(2);
    let m = h.last(1);
    assert_eq!(m["type"], "members");
    assert_eq!(m["peers"].as_array().unwrap().len(), 1);
}

#[test]
fn welcome_peer_shapes_match_the_node_server() {
    let mut h = H::open();
    h.connect(1);
    h.connect(2);
    h.hello(1, "baby", "r", 2);
    assert_eq!(h.inbox[&1][2], json!({"type":"peer","peerId":null}));
    h.hello(2, "parent", "r", 2);
    let baby_id = h.client_id(1);
    let parent_id = h.client_id(2);
    assert_eq!(h.inbox[&2][2], json!({"type":"peer","peerId":baby_id}));
    assert_eq!(h.last(1), &json!({"type":"peer","peerId":parent_id}));
    assert_eq!(
        h.inbox[&2][1],
        json!({"type":"members","peers":[
            {"clientId":baby_id,"role":"baby"},{"clientId":parent_id,"role":"parent"}]})
    );
    let id = h.client_id(1);
    assert_eq!(id.len(), 36);
    assert_eq!(id.as_bytes()[14], b'4');
}
