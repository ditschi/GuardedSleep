//! Heartbeat acknowledgements and the round-trip time (`quiet-link-no-rtp`, `link-supervision`).

use super::common::*;
use crate::protocol::{DataMessage, parse_data_message};

/// The last heartbeat the attempt sent in `events`, parsed.
fn sent_heartbeat(events: &[crate::attempt::AttemptEvent]) -> (u64, Option<u64>, Option<u64>) {
    let text = texts(events).pop().expect("a heartbeat was sent");
    match parse_data_message(&text) {
        Some(DataMessage::Heartbeat {
            seq,
            ack,
            ack_hold_ms,
            ..
        }) => (seq, ack, ack_hold_ms),
        other => panic!("not a heartbeat: {other:?}"),
    }
}

fn peer_heartbeat(seq: u64, ack: Option<u64>, hold: Option<u64>) -> String {
    let mut m = format!(r#"{{"type":"heartbeat","v":3,"t":1,"seq":{seq}"#);
    if let Some(a) = ack {
        m.push_str(&format!(r#","ack":{a}"#));
    }
    if let Some(h) = hold {
        m.push_str(&format!(r#","ack_hold_ms":{h}"#));
    }
    m.push('}');
    m
}

// spec: link-supervision/round-trip-time-without-synchronised-clocks
#[test]
fn a_heartbeat_has_no_ack_until_a_peer_heartbeat_arrived() {
    let (mut baby, _parent) = verified_pair();
    let (_, ack, hold) = sent_heartbeat(&baby.tick(at(5_006)));
    assert_eq!((ack, hold), (None, None));
}

// spec: link-supervision/round-trip-time-without-synchronised-clocks
#[test]
fn a_heartbeat_acks_the_last_peer_heartbeat_with_the_hold_time() {
    let (mut baby, _parent) = verified_pair();
    baby.tick(at(5_006));
    baby.on_data_message(at(6_000), &peer_heartbeat(3, None, None));
    let (_, ack, hold) = sent_heartbeat(&baby.tick(at(10_006)));
    assert_eq!(ack, Some(3));
    assert_eq!(hold, Some(4_006));
}

// spec: link-supervision/round-trip-time-without-synchronised-clocks
#[test]
fn the_rtt_is_the_time_since_our_send_minus_the_peer_hold_time() {
    let (mut baby, _parent) = verified_pair();
    let (seq, _, _) = sent_heartbeat(&baby.tick(at(5_006)));
    assert_eq!(baby.last_rtt_ms(), None);
    baby.on_data_message(at(5_806), &peer_heartbeat(1, Some(seq), Some(300)));
    assert_eq!(baby.last_rtt_ms(), Some(500));
}

// spec: link-supervision/round-trip-time-without-synchronised-clocks
#[test]
fn an_ack_of_an_unknown_heartbeat_gives_no_rtt() {
    let (mut baby, _parent) = verified_pair();
    baby.tick(at(5_006));
    baby.on_data_message(at(5_806), &peer_heartbeat(1, Some(999), Some(0)));
    assert_eq!(baby.last_rtt_ms(), None);
}

// spec: link-supervision/round-trip-time-without-synchronised-clocks
#[test]
fn the_memory_of_send_times_is_bounded() {
    let (mut baby, _parent) = verified_pair();
    let mut now = 5_006;
    let mut seqs = Vec::new();
    for _ in 0..200 {
        seqs.push(sent_heartbeat(&baby.tick(at(now))).0);
        baby.on_data_message(at(now + 1), &peer_heartbeat(1, None, None));
        now += 5_000;
    }
    let (first, last) = (seqs[0], seqs[seqs.len() - 1]);
    // The newest heartbeat is remembered, the oldest was dropped long ago.
    baby.on_data_message(at(now), &peer_heartbeat(2, Some(last), Some(0)));
    assert!(baby.last_rtt_ms().is_some(), "the newest send time is kept");
    baby.on_data_message(at(now + 1), &peer_heartbeat(3, Some(first), Some(0)));
    assert_ne!(
        baby.last_rtt_ms(),
        Some(now + 1 - 5_006),
        "the oldest send time must have been forgotten"
    );
}
