//! Rate limits and connection caps.

use super::common::*;

#[test]
fn rate_limits_hello_attempts_per_client() {
    let mut h = H::new(RelayConfig {
        hello_rate_per_min: 2,
        new_room_rate_per_min: 0,
        ..RelayConfig::default()
    });
    for i in 0..2u64 {
        h.seat_from(10 + i, 99, "baby", &format!("r-hello-{i}"));
        assert_eq!(h.first(10 + i)["type"], "welcome");
        h.close(10 + i);
    }
    h.seat_from(20, 99, "baby", "r-hello-3");
    h.assert_refused(20, "RATE_LIMITED", CloseReason::RateLimited);
    h.seat_from(21, 100, "baby", "r-hello-4");
    assert!(h.joined(21), "another client key has its own budget");
}

#[test]
fn the_eleventh_new_room_of_one_client_within_a_minute_is_rate_limited_by_default() {
    let mut h = H::new(RelayConfig {
        hello_rate_per_min: 0,
        ..RelayConfig::default()
    });
    let rooms: Vec<String> = (0..11).map(|i| format!("r-stuff-{i}")).collect();
    for (id, room) in (100..).zip(&rooms[..10]) {
        h.seat_from(id, 7, "baby", room);
        assert!(h.joined(id));
    }
    h.seat_from(200, 7, "baby", &rooms[10]);
    h.assert_refused(200, "RATE_LIMITED", CloseReason::RateLimited);
}

#[test]
fn rate_limits_new_rooms_but_not_joins_of_existing_rooms() {
    let mut h = H::new(RelayConfig {
        hello_rate_per_min: 0,
        new_room_rate_per_min: 1,
        ..RelayConfig::default()
    });
    h.seat_from(1, 5, "baby", "r-new-1");
    h.seat_from(2, 5, "parent", "r-new-1");
    assert!(h.joined(1) && h.joined(2));
    h.seat_from(3, 5, "baby", "r-new-2");
    h.assert_refused(3, "RATE_LIMITED", CloseReason::RateLimited);
    assert_eq!(h.first(3)["message"], "too many rooms");
}

#[test]
fn rate_limit_budgets_refill_with_time() {
    let mut h = H::new(RelayConfig {
        hello_rate_per_min: 1,
        new_room_rate_per_min: 0,
        ..RelayConfig::default()
    });
    h.seat_from(1, 5, "baby", "r1");
    h.close(1);
    h.seat_from(2, 5, "baby", "r1");
    assert_eq!(h.first(2)["code"], "RATE_LIMITED");
    h.now += 60_000;
    h.seat_from(3, 5, "baby", "r1");
    assert_eq!(h.first(3)["type"], "welcome");
}

#[test]
fn connections_are_capped() {
    let mut h = H::new(RelayConfig {
        max_connections: 2,
        ..RelayConfig::default()
    });
    h.connect(1);
    h.connect(2);
    h.connect(3);
    assert_eq!(h.closed[&3], CloseReason::Capacity);
    assert_eq!(h.relay.conn_count(), 2);
}

#[test]
fn one_client_cannot_hold_more_than_its_share_of_connections() {
    let mut h = H::new(RelayConfig {
        max_connections_per_client: 3,
        ..RelayConfig::default()
    });
    for id in 1..=3 {
        h.connect_from(id, 7);
    }
    h.connect_from(4, 7);
    assert_eq!(h.closed[&4], CloseReason::Capacity);
    assert_eq!(h.relay.conn_count(), 3);
    // Another client is unaffected.
    h.connect_from(5, 8);
    assert!(!h.closed.contains_key(&5));
    // A freed slot is usable again, and the refused connection did not count.
    h.close(1);
    h.connect_from(6, 7);
    assert!(!h.closed.contains_key(&6));
    h.connect_from(7, 7);
    assert_eq!(h.closed[&7], CloseReason::Capacity);
}

#[test]
fn connections_dropped_by_the_relay_free_the_client_slot() {
    let mut h = H::new(RelayConfig {
        max_connections_per_client: 1,
        ..RelayConfig::default()
    });
    h.connect_from(1, 7);
    h.tick(30_000);
    assert_eq!(h.closed[&1], CloseReason::HelloTimeout);
    h.connect_from(2, 7);
    assert!(!h.closed.contains_key(&2));
}

#[test]
fn the_connection_cap_per_client_can_be_disabled() {
    let mut h = H::new(RelayConfig {
        max_connections_per_client: 0,
        ..RelayConfig::default()
    });
    for id in 1..=50 {
        h.connect_from(id, 7);
    }
    assert_eq!(h.relay.conn_count(), 50);
}

#[test]
fn a_connection_that_floods_before_joining_is_closed() {
    let mut h = H::new(RelayConfig {
        frame_rate_unjoined_per_min: 5,
        ..RelayConfig::default()
    });
    h.connect(1);
    for _ in 0..5 {
        h.send(1, PING);
    }
    assert!(!h.closed.contains_key(&1));
    h.send(1, PING);
    assert_eq!(h.last(1)["code"], "RATE_LIMITED");
    assert_eq!(h.closed[&1], CloseReason::RateLimited);
    assert_eq!(h.relay.conn_count(), 0);
}

#[test]
fn a_joined_connection_has_its_own_larger_frame_budget_that_refills() {
    let mut h = H::new(RelayConfig {
        frame_rate_unjoined_per_min: 2,
        frame_rate_per_min: 6,
        ping_interval_ms: 3_600_000,
        ..unlimited()
    });
    h.connect(1);
    h.hello(1, "baby", ROOM_V3, 3);
    assert!(h.joined(1));
    for _ in 0..6 {
        h.send(1, PING);
    }
    assert!(!h.closed.contains_key(&1), "joined budget is separate");
    h.tick(10_000);
    h.send(1, PING);
    assert!(!h.closed.contains_key(&1), "one token refilled in 10 s");
    h.send(1, PING);
    assert_eq!(h.closed[&1], CloseReason::RateLimited);
    assert_eq!(h.relay.room_count(), 0);
}

#[test]
fn one_flooding_connection_does_not_limit_another() {
    let mut h = H::new(RelayConfig {
        frame_rate_unjoined_per_min: 1,
        ..RelayConfig::default()
    });
    h.connect(1);
    h.connect(2);
    h.send(1, PING);
    h.send(1, PING);
    assert_eq!(h.closed[&1], CloseReason::RateLimited);
    h.send(2, PING);
    assert_eq!(h.types(2), ["pong"]);
}
