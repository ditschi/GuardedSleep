//! Rate limits and connection caps.

use super::common::*;

/// The rate-limit key of the client whose budgets the tests drain.
const SAME_NET: ClientKey = ClientKey(5);

/// Only the new-room budget is limited: one room per minute.
fn one_new_room_per_min() -> RelayConfig {
    RelayConfig {
        hello_rate_per_min: 0,
        new_room_rate_per_min: 1,
        ..RelayConfig::default()
    }
}

/// Only the hello budget is limited: one hello per minute.
fn one_hello_per_min() -> RelayConfig {
    RelayConfig {
        hello_rate_per_min: 1,
        new_room_rate_per_min: 0,
        ..RelayConfig::default()
    }
}

#[test]
fn rate_limits_hello_attempts_per_client() {
    let mut h = H::new(RelayConfig {
        hello_rate_per_min: 2,
        new_room_rate_per_min: 0,
        ..RelayConfig::default()
    });
    for i in 0..2u64 {
        h.seat_from(
            ConnId(10 + i),
            ClientKey(99),
            Role::Baby,
            &format!("r-hello-{i}"),
        );
        h.first_is_welcome(ConnId(10 + i));
        h.close(ConnId(10 + i));
    }
    h.seat_from(ConnId(20), ClientKey(99), Role::Baby, "r-hello-3");
    h.assert_refused(ConnId(20), "RATE_LIMITED", CloseReason::RateLimited);
    h.seat_from(ConnId(21), ClientKey(100), Role::Baby, "r-hello-4");
    assert!(
        h.joined(ConnId(21)),
        "another client key has its own budget"
    );
}

#[test]
fn the_eleventh_new_room_of_one_client_within_a_minute_is_rate_limited_by_default() {
    let mut h = H::new(RelayConfig {
        hello_rate_per_min: 0,
        ..RelayConfig::default()
    });
    let rooms: Vec<String> = (0..11).map(|i| format!("r-stuff-{i}")).collect();
    for (id, room) in (100..).zip(&rooms[..10]) {
        h.seat_from(ConnId(id), ClientKey(7), Role::Baby, room);
        h.first_is_welcome(ConnId(id));
    }
    h.seat_from(ConnId(200), ClientKey(7), Role::Baby, &rooms[10]);
    h.assert_refused(ConnId(200), "RATE_LIMITED", CloseReason::RateLimited);
}

#[test]
fn rate_limits_new_rooms_but_not_joins_of_existing_rooms() {
    let mut h = H::new(one_new_room_per_min());
    h.seat_from(ConnId(1), SAME_NET, Role::Baby, "r-new-1");
    h.seat_from(ConnId(2), SAME_NET, Role::Parent, "r-new-1");
    assert!(h.joined(ConnId(1)) && h.joined(ConnId(2)));
    h.seat_from(ConnId(3), SAME_NET, Role::Baby, "r-new-2");
    h.assert_refused(ConnId(3), "RATE_LIMITED", CloseReason::RateLimited);
    assert_eq!(h.first(ConnId(3))["message"], "too many rooms");
}

#[test]
fn rate_limit_budgets_refill_with_time() {
    let mut h = H::new(one_hello_per_min());
    h.seat_from(ConnId(1), SAME_NET, Role::Baby, "r1");
    h.close(ConnId(1));
    h.seat_from(ConnId(2), SAME_NET, Role::Baby, "r1");
    assert_eq!(h.first(ConnId(2))["code"], "RATE_LIMITED");
    h.now += 60_000;
    h.seat_from(ConnId(3), SAME_NET, Role::Baby, "r1");
    h.first_is_welcome(ConnId(3));
}

#[test]
fn connections_are_capped() {
    let mut h = H::new(RelayConfig {
        max_connections: 2,
        ..RelayConfig::default()
    });
    h.connect(ConnId(1));
    h.connect(ConnId(2));
    h.connect(ConnId(3));
    assert_eq!(h.closed[&ConnId(3)], CloseReason::Capacity);
    assert_eq!(h.relay.conn_count(), 2);
}

#[test]
fn one_client_cannot_hold_more_than_its_share_of_connections() {
    let mut h = H::new(RelayConfig {
        max_connections_per_client: 3,
        ..RelayConfig::default()
    });
    for id in 1..=3 {
        h.connect_from(ConnId(id), ClientKey(7));
    }
    h.connect_from(ConnId(4), ClientKey(7));
    assert_eq!(h.closed[&ConnId(4)], CloseReason::Capacity);
    assert_eq!(h.relay.conn_count(), 3);
    // Another client is unaffected.
    h.connect_from(ConnId(5), ClientKey(8));
    assert!(!h.closed.contains_key(&ConnId(5)));
    // A freed slot is usable again, and the refused connection did not count.
    h.close(ConnId(1));
    h.connect_from(ConnId(6), ClientKey(7));
    assert!(!h.closed.contains_key(&ConnId(6)));
    h.connect_from(ConnId(7), ClientKey(7));
    assert_eq!(h.closed[&ConnId(7)], CloseReason::Capacity);
}

#[test]
fn connections_dropped_by_the_relay_free_the_client_slot() {
    let mut h = H::new(RelayConfig {
        max_connections_per_client: 1,
        ..RelayConfig::default()
    });
    h.connect_from(ConnId(1), ClientKey(7));
    h.tick(30_000);
    assert_eq!(h.closed[&ConnId(1)], CloseReason::HelloTimeout);
    h.connect_from(ConnId(2), ClientKey(7));
    assert!(!h.closed.contains_key(&ConnId(2)));
}

#[test]
fn the_connection_cap_per_client_can_be_disabled() {
    let mut h = H::new(RelayConfig {
        max_connections_per_client: 0,
        ..RelayConfig::default()
    });
    for id in 1..=50 {
        h.connect_from(ConnId(id), ClientKey(7));
    }
    assert_eq!(h.relay.conn_count(), 50);
}

#[test]
fn a_connection_that_floods_before_joining_is_closed() {
    let mut h = H::new(RelayConfig {
        frame_rate_unjoined_per_min: 5,
        ..RelayConfig::default()
    });
    h.connect(ConnId(1));
    for _ in 0..5 {
        h.send(ConnId(1), PING);
    }
    assert!(!h.closed.contains_key(&ConnId(1)));
    h.send(ConnId(1), PING);
    assert_eq!(h.last(ConnId(1))["code"], "RATE_LIMITED");
    assert_eq!(h.closed[&ConnId(1)], CloseReason::RateLimited);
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
    h.connect(ConnId(1));
    h.hello(ConnId(1), Role::Baby, ROOM_V3, 3);
    assert!(h.joined(ConnId(1)));
    for _ in 0..6 {
        h.send(ConnId(1), PING);
    }
    assert!(
        !h.closed.contains_key(&ConnId(1)),
        "joined budget is separate"
    );
    h.tick(10_000);
    h.send(ConnId(1), PING);
    assert!(
        !h.closed.contains_key(&ConnId(1)),
        "one token refilled in 10 s"
    );
    h.send(ConnId(1), PING);
    assert_eq!(h.closed[&ConnId(1)], CloseReason::RateLimited);
    assert_eq!(h.relay.room_count(), 0);
}

#[test]
fn one_flooding_connection_does_not_limit_another() {
    let mut h = H::new(RelayConfig {
        frame_rate_unjoined_per_min: 1,
        ..RelayConfig::default()
    });
    h.connect(ConnId(1));
    h.connect(ConnId(2));
    h.send(ConnId(1), PING);
    h.send(ConnId(1), PING);
    assert_eq!(h.closed[&ConnId(1)], CloseReason::RateLimited);
    h.send(ConnId(2), PING);
    assert_eq!(h.types(ConnId(2)), ["pong"]);
}

/// A baby unit with two saved parent pairings (`multi-parent-pairings`) holds one socket per
/// mailbox in each of its two rooms, from one address, under the default limits. A restart closes
/// both sockets and dials both again; the emptied rooms are gone, so each restart is two new rooms
/// and two joins. Four rounds in one minute (the start and three restarts) stay inside 16 sockets,
/// 10 new rooms and 20 joins; the sixth round is the first to run into the new-room budget.
#[test]
fn a_baby_hub_with_two_rooms_and_restarts_stays_inside_the_default_limits() {
    let mut h = H::new(RelayConfig::default());
    let baby = ClientKey(31);
    let mut next = 0;
    let mut round = |h: &mut H| -> Vec<ConnId> {
        ["r-hub-a", "r-hub-b"]
            .into_iter()
            .map(|room| {
                next += 1;
                h.seat_from(ConnId(next), baby, Role::Baby, room);
                ConnId(next)
            })
            .collect()
    };
    let mut open = Vec::new();
    for n in 1..=5 {
        for c in open.drain(..) {
            h.close(c);
        }
        open = round(&mut h);
        assert!(
            open.iter()
                .all(|c| h.joined(*c) && !h.closed.contains_key(c)),
            "round {n}: both rooms joined"
        );
        assert_eq!(h.relay.conn_count(), 2, "round {n}: one socket per mailbox");
    }
    for c in open.drain(..) {
        h.close(c);
    }
    let sixth = round(&mut h);
    assert!(
        sixth
            .iter()
            .any(|c| h.closed.get(c) == Some(&CloseReason::RateLimited)),
        "the eleventh new room of the minute is the first refusal"
    );
}

/// A baby hub with ten saved parent pairings opens its rooms in waves of five, the second wave 20
/// seconds after the first (`parent-manager-role`, `link-supervision`). From one address that is
/// ten new rooms and ten sockets in a minute, exactly inside the default limits; an eleventh room
/// in the same minute is the first refusal.
// spec: link-supervision/ten-saved-one-mailbox
#[test]
fn a_baby_hub_with_ten_rooms_in_two_waves_stays_inside_the_default_limits() {
    let mut h = H::new(RelayConfig::default());
    let baby = ClientKey(32);
    for room in 0..10u64 {
        h.seat_from(
            ConnId(room + 1),
            baby,
            Role::Baby,
            &format!("r-wave-{room}"),
        );
        assert!(
            h.joined(ConnId(room + 1)) && !h.closed.contains_key(&ConnId(room + 1)),
            "room {room} joined"
        );
    }
    assert_eq!(h.relay.conn_count(), 10);
    h.seat_from(ConnId(11), baby, Role::Baby, "r-wave-10");
    assert_eq!(h.closed.get(&ConnId(11)), Some(&CloseReason::RateLimited));
}
