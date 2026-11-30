//! Ping, stale connections and the handshake deadline.

use super::common::*;

#[test]
fn terminates_a_baby_that_stops_answering_pings_and_frees_the_slot() {
    let mut h = H::fast_ping();
    h.seat(ConnId(1), Role::Baby, "r-stale");
    assert!(h.joined(ConnId(1)));
    h.tick(100);
    assert_eq!(h.pings[&ConnId(1)], 1);
    h.tick(100);
    assert_eq!(h.closed[&ConnId(1)], CloseReason::Stale);
    assert_eq!(h.relay.room_count(), 0);

    h.seat(ConnId(2), Role::Baby, "r-stale");
    assert_eq!(h.first(ConnId(2))["type"], "welcome");
}

#[test]
fn keeps_healthy_sockets_and_broadcasts_members_when_a_stale_parent_is_dropped() {
    let mut h = H::fast_ping();
    h.seat(ConnId(1), Role::Baby, "r-live");
    h.seat(ConnId(2), Role::Parent, "r-live");
    h.tick(100);
    h.relay.on_pong(ConnId(1));
    h.tick(100);
    assert_eq!(h.closed.get(&ConnId(1)), None);
    assert_eq!(h.closed[&ConnId(2)], CloseReason::Stale);
    let members = h.inbox[&ConnId(1)]
        .iter()
        .rev()
        .find(|m| m["type"] == "members")
        .unwrap();
    assert_eq!(members["peers"].as_array().unwrap().len(), 1);
    assert_eq!(members["peers"][0]["role"], "baby");
}

#[test]
fn any_frame_counts_as_a_pong() {
    let mut h = H::fast_ping();
    h.connect(ConnId(1));
    h.tick(100);
    h.send(ConnId(1), PING);
    h.tick(100);
    assert!(h.closed.is_empty());
}

#[test]
fn terminates_sockets_that_never_joined() {
    let mut h = H::fast_ping();
    h.connect(ConnId(1));
    h.tick(100);
    h.tick(100);
    assert_eq!(h.closed[&ConnId(1)], CloseReason::Stale);
    assert_eq!(h.relay.conn_count(), 0);
}

#[test]
fn closes_sockets_without_hello_after_the_hello_timeout() {
    let mut h = H::open();
    h.connect(ConnId(1));
    h.tick(29_999);
    assert!(h.closed.is_empty());
    h.relay.on_pong(ConnId(1));
    h.tick(1);
    assert_eq!(h.closed[&ConnId(1)], CloseReason::HelloTimeout);
    assert_eq!(h.closed[&ConnId(1)].code(), 1008);
}

#[test]
fn a_joined_socket_is_not_subject_to_the_hello_timeout() {
    let mut h = H::open();
    h.seat(ConnId(1), Role::Baby, "r");
    for _ in 0..10 {
        h.tick(10_000);
        h.relay.on_pong(ConnId(1));
    }
    assert!(h.closed.is_empty());
}

#[test]
fn a_silent_baby_is_stale_within_the_spec_bound_with_the_default_config() {
    // Spec: terminated within 20 s; the server ticks every 500 ms.
    let mut h = H::new(RelayConfig::default());
    h.connect(ConnId(1));
    h.hello(ConnId(1), Role::Baby, ROOM_V3, 3);
    assert!(h.joined(ConnId(1)));
    let mut elapsed = 0;
    while !h.closed.contains_key(&ConnId(1)) && elapsed <= 30_000 {
        h.tick(500);
        elapsed += 500;
    }
    assert_eq!(h.closed[&ConnId(1)], CloseReason::Stale);
    assert!(elapsed <= 20_500, "closed after {elapsed} ms");
    assert!(h.pings[&ConnId(1)] >= 1);
}
