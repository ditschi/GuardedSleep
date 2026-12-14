//! `LinkEvent::GateControl`: whether the parent may change the baby's gate. A parent that was
//! never pinned (a legacy pairing) is told `false` and reconnects once
//! (`parent-adjusts-sensitivity` D2).

use super::common::*;
use crate::link::*;
use crate::protocol::{DataMessage, DeviceStatus, Role};
use crate::time::MonoMs;

/// What the parent tells about the gate control when a status arrives at `now`.
fn told(l: &mut Link, now: MonoMs) -> Vec<bool> {
    let mut out = Vec::new();
    clocked(l, now).on_peer_message(DataMessage::DeviceStatus(DeviceStatus::default()), &mut out);
    events(out)
        .into_iter()
        .filter_map(|e| match e {
            LinkEvent::GateControl { allowed } => Some(allowed),
            _ => None,
        })
        .collect()
}

// spec: audio-monitoring/legacy-unpinned-parent
#[test]
fn an_unpinned_parent_is_told_it_may_not_and_only_once() {
    let mut l = started(Role::Parent).0;
    l.trust_for_test();

    assert_eq!(told(&mut l, at(1_000)), vec![false]);
    assert_eq!(told(&mut l, at(2_000)), Vec::<bool>::new());
}

// spec: device-setup/control-on-the-monitoring-screen
#[test]
fn a_pinned_parent_is_told_it_may() {
    let mut l = started(Role::Parent).0;
    l.pin_for_test();
    l.trust_for_test();

    assert_eq!(told(&mut l, at(1_000)), vec![true]);
}

// spec: audio-monitoring/legacy-unpinned-parent
#[test]
fn the_gate_control_is_told_again_on_a_new_attempt() {
    let mut l = started(Role::Parent).0;
    l.trust_for_test();
    assert_eq!(told(&mut l, at(1_000)), vec![false]);

    l.trust_for_test();

    assert_eq!(told(&mut l, at(2_000)), vec![false]);
}
