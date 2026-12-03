//! Joining a room: versions, room ids, role caps and what members see.

use super::common::*;

#[test]
fn rejects_second_hello_on_same_connection() {
    let mut h = H::open();
    h.seat(ConnId(1), Role::Baby, "r1");
    assert_eq!(h.types(ConnId(1)), ["welcome", "members", "peer"]);
    h.hello(ConnId(1), Role::Parent, "r1", 2);
    assert_eq!(h.last(ConnId(1))["type"], "error");
    assert_eq!(h.last(ConnId(1))["code"], "INVALID_MESSAGE");
    assert!(h.closed.is_empty());
}

/// Two members of `role` join `room`; the second is refused with `code` and closed for `reason`.
fn second_of_a_role_is_refused(role: Role, room: &str, code: &str, reason: CloseReason) -> H {
    let mut h = H::open();
    h.seat(ConnId(1), role, room);
    h.seat(ConnId(2), role, room);
    h.assert_refused(ConnId(2), code, reason);
    h
}

#[test]
fn rejects_a_second_baby_in_the_same_room() {
    let h = second_of_a_role_is_refused(
        Role::Baby,
        "r-baby-twice",
        "BABY_TAKEN",
        CloseReason::BabyTaken,
    );
    assert_eq!(h.closed[&ConnId(2)].code(), 1008);
    assert_eq!(h.relay.room_count(), 1);
}

#[test]
fn accepts_v2_and_v3_and_pins_a_room_to_the_first_members_version() {
    let mut h = H::open();
    for id in 1..=4 {
        h.connect(ConnId(id));
    }
    h.hello(ConnId(1), Role::Baby, ROOM_V3, 3);
    assert!(h.joined(ConnId(1)));
    h.hello(ConnId(2), Role::Parent, ROOM_V3, 2);
    assert_eq!(h.first(ConnId(2))["code"], "UNSUPPORTED_PROTOCOL");
    assert_eq!(h.closed[&ConnId(2)], CloseReason::VersionMismatch);
    h.connect(ConnId(5));
    h.hello(ConnId(5), Role::Parent, ROOM_V3, 3);
    assert!(h.joined(ConnId(5)));
    h.hello(ConnId(4), Role::Baby, "r-v4", 4);
    assert_eq!(h.first(ConnId(4))["code"], "UNSUPPORTED_PROTOCOL");
}

#[test]
fn a_room_is_unpinned_when_it_empties() {
    let mut h = H::open();
    h.seat(ConnId(1), Role::Baby, ROOM_V3);
    h.close(ConnId(1));
    h.connect(ConnId(2));
    h.hello(ConnId(2), Role::Baby, ROOM_V3, 3);
    assert!(h.joined(ConnId(2)));
}

#[test]
fn requires_22_base64url_chars_for_v3_room_ids() {
    let mut h = H::open();
    h.connect(ConnId(1));
    h.hello(ConnId(1), Role::Baby, "short-room", 3);
    assert_eq!(h.first(ConnId(1))["code"], "INVALID_MESSAGE");
    assert_eq!(h.closed[&ConnId(1)], CloseReason::InvalidRoomId);
    h.connect(ConnId(2));
    h.hello(ConnId(2), Role::Baby, "AAAAAAAAAAAAAAAAAAAA+A", 3);
    assert_eq!(h.first(ConnId(2))["code"], "INVALID_MESSAGE");
}

// spec: pairing/second-parent-in-the-room
#[test]
fn defaults_to_one_parent_per_room() {
    second_of_a_role_is_refused(Role::Parent, "r-cap", "PARENT_CAP", CloseReason::ParentCap);
}

#[test]
fn allows_one_baby_and_up_to_the_parent_cap() {
    let mut h = H::new(RelayConfig {
        max_parents_per_room: 2,
        ..unlimited()
    });
    for (id, role) in [
        (1, Role::Baby),
        (2, Role::Parent),
        (3, Role::Parent),
        (4, Role::Parent),
    ] {
        h.connect(ConnId(id));
        h.hello(ConnId(id), role, "r", 2);
    }
    assert!(h.joined(ConnId(1)) && h.joined(ConnId(2)) && h.joined(ConnId(3)));
    assert_eq!(h.first(ConnId(4))["code"], "PARENT_CAP");
}

#[test]
fn empty_rooms_are_deleted() {
    let mut h = H::open();
    h.seat(ConnId(1), Role::Baby, "r");
    assert_eq!(h.relay.room_count(), 1);
    h.close(ConnId(1));
    assert_eq!(h.relay.room_count(), 0);
    assert_eq!(h.relay.conn_count(), 0);
}

#[test]
fn leaving_broadcasts_the_remaining_members() {
    let mut h = H::open();
    h.pair("r");
    h.close(ConnId(2));
    let m = h.last(ConnId(1));
    assert_eq!(m["type"], "members");
    assert_eq!(m["peers"].as_array().unwrap().len(), 1);
}

#[test]
fn welcome_peer_shapes_match_the_node_server() {
    let mut h = H::open();
    h.connect(ConnId(1));
    h.connect(ConnId(2));
    h.hello(ConnId(1), Role::Baby, "r", 2);
    assert_eq!(h.inbox[&ConnId(1)][2], json!({"type":"peer","peerId":null}));
    h.hello(ConnId(2), Role::Parent, "r", 2);
    let baby_id = h.client_id(ConnId(1));
    let parent_id = h.client_id(ConnId(2));
    assert_eq!(
        h.inbox[&ConnId(2)][2],
        json!({"type":"peer","peerId":baby_id})
    );
    assert_eq!(
        h.last(ConnId(1)),
        &json!({"type":"peer","peerId":parent_id})
    );
    assert_eq!(
        h.inbox[&ConnId(2)][1],
        json!({"type":"members","peers":[
            {"clientId":baby_id,"role":"baby"},{"clientId":parent_id,"role":"parent"}]})
    );
    let id = h.client_id(ConnId(1));
    assert_eq!(id.len(), 36);
    assert_eq!(id.as_bytes()[14], b'4');
}
