//! The parent's noise event as the core already ends it: 120 000 ms after the last loud report.
//! These pin built behaviour; the new end-of-event API is in `noise_event_end`.

use super::common::*;
use crate::link::*;
use crate::protocol::{DataMessage, DeviceStatus, Role};

fn parent() -> Link {
    started(Role::Parent).0
}

fn alert(l: &mut Link, ms: u64) {
    let msg = DataMessage::NoiseAlert {
        rms: 0.5,
        t: ms as f64,
        probe: false,
    };
    clocked(l, at(ms)).on_peer_message(msg, &mut Vec::new());
}

fn loud_heartbeat(l: &mut Link, ms: u64) {
    let msg = DataMessage::Heartbeat {
        t: ms as f64,
        seq: 1,
        battery: None,
        rms: Some(0.5),
        loud: true,
        active: false,
    };
    clocked(l, at(ms)).on_peer_message(msg, &mut Vec::new());
}

/// When the running event began: unchanged means the event was continued.
fn event_started(l: &Link) -> u64 {
    l.watch.event.as_ref().expect("an event runs").started
}

#[test]
fn noise_just_before_the_event_ends_continues_it() {
    // spec: parent-alerts/noise-just-before-the-event-ends
    let mut l = parent();
    alert(&mut l, 0);
    alert(&mut l, 119_999);
    assert_eq!(event_started(&l), 0);
}

#[test]
fn noise_after_a_minute_continues_the_event() {
    // spec: parent-alerts/baby-fusses-again-after-a-minute
    let mut l = parent();
    alert(&mut l, 0);
    alert(&mut l, 60_000);
    assert_eq!(event_started(&l), 0);
}

#[test]
fn a_loud_heartbeat_extends_the_event() {
    // spec: parent-alerts/a-loud-heartbeat-extends-the-event
    let mut l = parent();
    alert(&mut l, 0);
    loud_heartbeat(&mut l, 100_000);
    alert(&mut l, 200_000);
    assert_eq!(event_started(&l), 0);
}

#[test]
fn a_loud_heartbeat_during_a_talk_pause_does_not_extend_the_event() {
    // spec: parent-alerts/a-loud-heartbeat-during-a-talk-does-not-extend-the-event-edge
    let mut l = parent();
    alert(&mut l, 0);
    l.watch.peer_status = Some(DeviceStatus {
        noise_paused: Some(true),
        ..DeviceStatus::default()
    });
    loud_heartbeat(&mut l, 100_000);
    alert(&mut l, 130_000);
    assert_eq!(event_started(&l), 130_000);
}
