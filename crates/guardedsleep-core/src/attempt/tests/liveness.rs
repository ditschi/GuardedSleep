//! Delivery of verified messages, heartbeats and the liveness and attempt timeouts.

use super::common::*;
use crate::attempt::{Attempt, AttemptEvent};
use crate::protocol::{DataMessage, Role};

#[test]
fn verified_messages_are_delivered_and_keep_the_attempt_alive() {
    let (_baby, mut parent) = verified_pair();
    let hb = r#"{"type":"heartbeat","v":3,"t":1,"seq":1}"#;
    let ev = parent.on_data_message(at(10_000), hb);
    assert!(matches!(
        ev.as_slice(),
        [AttemptEvent::Message(DataMessage::Heartbeat { .. })]
    ));
    assert_eq!(parent.last_alive(), at(10_000));
    assert!(
        parent
            .tick(at(24_000))
            .iter()
            .all(|e| *e != AttemptEvent::LivenessLost)
    );
    assert_eq!(parent.tick(at(25_001)), vec![AttemptEvent::LivenessLost]);
    assert!(parent.is_finished() && parent.is_verified());
}

#[test]
fn liveness_counts_any_datachannel_message() {
    let (_baby, mut parent) = verified_pair();
    parent.on_data_message(at(12_000), "garbage");
    assert_eq!(parent.last_alive(), at(12_000));
}

#[test]
fn heartbeats_are_sent_on_schedule_by_both_roles() {
    let (mut baby, mut parent) = verified_pair();
    // Verified at t = 6 with an immediate heartbeat; the next one is due 5 s later.
    for a in [&mut baby, &mut parent] {
        assert!(texts(&a.tick(at(5_005))).is_empty());
        assert_eq!(texts(&a.tick(at(5_006))).len(), 1);
        assert!(texts(&a.tick(at(10_005))).is_empty());
        assert_eq!(texts(&a.tick(at(10_006))).len(), 1);
    }
}

#[test]
fn baby_heartbeat_carries_rms() {
    let (mut baby, _parent) = verified_pair();
    baby.set_heartbeat_rms(Some(0.25));
    let t = texts(&baby.tick(at(5_006))).pop().unwrap();
    assert!(t.contains("\"rms\":0.25"));
}

#[test]
fn baby_heartbeat_carries_the_loud_flag() {
    let (mut baby, _parent) = verified_pair();
    baby.set_heartbeat_loud(true);
    let t = texts(&baby.tick(at(5_006))).pop().unwrap();
    assert!(t.contains("\"loud\":true"));
}

#[test]
fn unverified_attempt_times_out() {
    let mut a = Attempt::new(cfg(Role::Baby, &PSK), at(100));
    assert!(a.tick(at(20_099)).is_empty());
    assert_eq!(
        a.tick(at(20_100)),
        vec![AttemptEvent::Failed("attempt_timeout".into())]
    );
    assert!(a.is_finished());
    assert!(a.tick(at(30_000)).is_empty());
}

#[test]
fn data_channel_close_and_pc_failure_finish_the_attempt() {
    let mut a = Attempt::new(cfg(Role::Parent, &PSK), at(0));
    assert!(a.on_pc_state("connected").is_empty());
    assert!(a.on_pc_state("disconnected").is_empty());
    assert_eq!(
        a.on_pc_state("failed"),
        vec![AttemptEvent::Failed("peer_connection_failed".into())]
    );
    assert!(a.on_pc_state("closed").is_empty());

    let mut b = Attempt::new(cfg(Role::Parent, &PSK), at(0));
    assert_eq!(
        b.on_data_closed(),
        vec![AttemptEvent::Failed("data_channel_closed".into())]
    );
}
