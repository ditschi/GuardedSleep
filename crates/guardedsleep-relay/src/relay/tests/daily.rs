//! The daily count of active pairings: what `roll_day` reports after joins and leaves.

use super::super::daily::DAILY_ID_LIMIT;
use super::common::*;

/// 10 January 2027, the day of the examples.
const DAY: UtcDay = UtcDay(20_828);
const NEXT_DAY: UtcDay = UtcDay(20_829);
const DAY_AFTER: UtcDay = UtcDay(20_830);

const HOUR_MS: Millis = 3_600_000;

/// A relay that counted [`DAY`] from its start.
fn counting() -> H {
    let mut h = H::open();
    h.relay.roll_day(UtcDay(DAY.0 - 1));
    h.relay.roll_day(DAY);
    h
}

fn total(day: UtcDay, count: usize) -> Option<DayTotal> {
    Some(DayTotal {
        day,
        count,
        incomplete: false,
    })
}

fn incomplete(day: UtcDay, count: usize) -> Option<DayTotal> {
    Some(DayTotal {
        day,
        count,
        incomplete: true,
    })
}

/// A derived room id, as a v3 hello names it.
struct RoomId(String);

/// The derived room id of pairing number `n`.
fn room(n: u64) -> RoomId {
    RoomId(format!("{n:022}"))
}

/// The room id of the pairing the single-pairing examples use.
fn own_room() -> RoomId {
    RoomId(ROOM_V3.to_owned())
}

/// Connects `conn` and joins it to `room` with a v3 hello.
fn join(h: &mut H, conn: ConnId, role: Role, room: &RoomId) {
    h.connect(conn);
    h.hello(conn, role, &room.0, 3);
    assert!(h.joined(conn), "connection {} was not seated", conn.0);
}

/// The connection after `conn`: the parent device of the pairing that `conn` opened.
fn partner(conn: ConnId) -> ConnId {
    ConnId(conn.0 + 1)
}

/// The baby and the parent device of `room` join on `conn` and its partner.
fn pair(h: &mut H, conn: ConnId, room: &RoomId) {
    join(h, conn, Role::Baby, room);
    join(h, partner(conn), Role::Parent, room);
}

fn leave(h: &mut H, conn: ConnId) {
    h.close(conn);
    h.close(partner(conn));
}

/// `count` different pairings connect.
fn pairings(h: &mut H, count: u64) {
    for n in 0..count {
        pair(h, ConnId(2 * n + 1), &room(n));
    }
}

// spec: signaling-relay/same-pairing-connects-five-times
#[test]
fn the_same_pairing_connecting_five_times_is_counted_once() {
    let mut h = counting();
    for n in 0..5 {
        pair(&mut h, ConnId(2 * n + 1), &own_room());
        leave(&mut h, ConnId(2 * n + 1));
    }
    assert_eq!(h.relay.roll_day(NEXT_DAY), total(DAY, 1));
}

// spec: signaling-relay/baby-with-two-parent-devices
#[test]
fn a_baby_with_two_parent_devices_counts_two_pairings() {
    let mut h = counting();
    pair(&mut h, ConnId(1), &room(1));
    pair(&mut h, ConnId(3), &room(2));
    assert_eq!(h.relay.roll_day(NEXT_DAY), total(DAY, 2));
}

// spec: signaling-relay/baby-waits-alone
#[test]
fn a_baby_waiting_alone_is_not_counted() {
    let mut h = counting();
    join(&mut h, ConnId(1), Role::Baby, &own_room());
    assert_eq!(h.relay.roll_day(NEXT_DAY), total(DAY, 0));
}

// spec: signaling-relay/session-over-midnight
#[test]
fn a_session_over_midnight_counts_only_on_the_day_it_started() {
    let mut h = counting();
    // 22:00 UTC.
    h.now = 22 * HOUR_MS;
    pair(&mut h, ConnId(1), &own_room());
    h.now += 2 * HOUR_MS;
    assert_eq!(h.relay.roll_day(NEXT_DAY), total(DAY, 1));
    // 06:00 UTC, without a reconnect.
    h.now += 6 * HOUR_MS;
    h.send(ConnId(1), PING);
    leave(&mut h, ConnId(1));
    assert_eq!(h.relay.roll_day(DAY_AFTER), total(NEXT_DAY, 0));
}

// spec: signaling-relay/restart-in-the-afternoon-failure
#[test]
fn a_restart_in_the_afternoon_marks_the_day_incomplete() {
    let mut before = counting();
    pairings(&mut before, 20);
    assert_eq!(before.relay.counted_ids(), 20);
    drop(before);

    // The restarted server learns the day for the first time at 15:00 UTC.
    let mut after = H::open();
    assert_eq!(after.relay.roll_day(DAY), None);
    pairings(&mut after, 12);
    assert_eq!(after.relay.roll_day(NEXT_DAY), incomplete(DAY, 12));
}

// spec: signaling-relay/made-up-rooms-reach-the-limit-attack
#[test]
fn made_up_rooms_stop_at_the_limit_and_pairing_goes_on() {
    let mut h = counting();
    h.relay.set_daily_id_limit(3);
    pairings(&mut h, 5);
    assert_eq!(h.relay.counted_ids(), 3);

    // The fifth pairing is beyond the limit: it is seated and its signals are forwarded.
    let signal = json!({"type":"signal","roomId":room(4).0,"payload":{"n":1}}).to_string();
    h.send(ConnId(10), &signal);
    assert_eq!(h.last(ConnId(9))["type"], "signal");
    assert_eq!(h.last(ConnId(9))["payload"]["n"], 1);
    assert!(h.closed.is_empty());

    assert_eq!(h.relay.roll_day(NEXT_DAY), incomplete(DAY, 3));
}

#[test]
fn a_day_that_ends_exactly_at_the_limit_is_complete() {
    let mut h = counting();
    h.relay.set_daily_id_limit(3);
    pairings(&mut h, 3);
    // A pairing that is already counted connects again: nothing is left out.
    leave(&mut h, ConnId(1));
    pair(&mut h, ConnId(101), &room(0));
    assert_eq!(h.relay.roll_day(NEXT_DAY), total(DAY, 3));
}

#[test]
fn the_production_limit_is_a_hundred_thousand_ids() {
    assert_eq!(DAILY_ID_LIMIT, 100_000);
}

#[test]
fn a_v2_room_is_not_counted() {
    let mut h = counting();
    h.pair("r");
    assert_eq!(h.relay.roll_day(NEXT_DAY), total(DAY, 0));
}

#[test]
fn a_skipped_day_makes_the_new_day_incomplete() {
    let mut h = counting();
    assert_eq!(h.relay.roll_day(DAY), None);
    assert_eq!(h.relay.roll_day(DAY_AFTER), total(DAY, 0));
    assert_eq!(
        h.relay.roll_day(UtcDay(DAY_AFTER.0 + 1)),
        incomplete(DAY_AFTER, 0)
    );
}

#[test]
fn a_day_that_goes_backwards_makes_the_new_day_incomplete() {
    let mut h = counting();
    let earlier = UtcDay(DAY.0 - 1);
    assert_eq!(h.relay.roll_day(earlier), total(DAY, 0));
    assert_eq!(h.relay.roll_day(DAY), incomplete(earlier, 0));
}

#[test]
fn nothing_is_held_when_the_day_was_never_told() {
    let mut h = H::open();
    pair(&mut h, ConnId(1), &own_room());
    assert_eq!(h.relay.counted_ids(), 0);
}

#[test]
fn the_debug_output_names_no_counted_room() {
    let mut h = counting();
    pair(&mut h, ConnId(1), &own_room());
    // The room itself is gone, so only the count still knows the id.
    leave(&mut h, ConnId(1));
    assert_eq!(h.relay.counted_ids(), 1);
    let shown = format!("{:?}", h.relay);
    assert!(!shown.contains(ROOM_V3));
    assert!(shown.contains("CountedIds(1)"), "{shown}");
}
