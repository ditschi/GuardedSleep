//! Connecting, heartbeats, status and noise on the happy path.

use crate::common::*;
use guardedsleep_core::link::{LinkEvent, LinkState};
use guardedsleep_core::protocol::{DeviceStatus, Dnd, Ringer, UnitWarning};

#[test]
fn happy_path_connects_and_exchanges_heartbeats_status_and_noise() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    assert_eq!(
        w.nodes[BABY].link.room_id(),
        w.nodes[PARENT].link.room_id(),
        "same PSK gives the same room"
    );
    w.start(BABY, 1);
    w.status_input(
        BABY,
        DeviceStatus {
            battery_pct: Some(87),
            charging: Some(true),
            ringer: Some(Ringer::Normal),
            dnd: Some(Dnd::Off),
            ..Default::default()
        },
    );
    w.start(PARENT, 2);
    w.advance(5_000);
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.live_attempts(BABY), 1);
    assert_eq!(w.live_attempts(PARENT), 1);

    // Baby status arrives once after verification, with the exact battery percent.
    let statuses: Vec<_> = w.nodes[PARENT]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::PeerStatus { status } => Some(status.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].battery_pct, Some(87));
    assert_eq!(statuses[0].charging, Some(true));

    let m = w.mark(PARENT);
    w.advance(30_000);
    let beats = w.count_events(PARENT, m, |e| matches!(e, LinkEvent::PeerHeartbeat { .. }));
    assert!(beats >= 2, "parent saw {beats} baby heartbeats");

    let m = w.mark(PARENT);
    loud(&mut w, 1_000);
    assert!(
        w.count_events(PARENT, m, |e| matches!(
            e,
            LinkEvent::NoiseAlert { probe: false, .. }
        )) >= 1
    );
    assert_eq!(w.nodes[BABY].mic_calls.first(), Some(&true));
}

#[test]
fn status_is_sent_only_on_change() {
    let mut w = World::connected();
    let count = |w: &World| {
        w.nodes[PARENT]
            .events
            .iter()
            .filter(|e| matches!(e, LinkEvent::PeerStatus { .. }))
            .count()
    };
    let before = count(&w);
    let s = DeviceStatus {
        battery_pct: Some(80),
        ..Default::default()
    };
    w.status_input(BABY, s.clone());
    assert_eq!(count(&w), before + 1);
    w.status_input(BABY, s.clone());
    assert_eq!(count(&w), before + 1, "the same value is not sent again");
    w.status_input(
        BABY,
        DeviceStatus {
            battery_pct: Some(81),
            ..Default::default()
        },
    );
    assert_eq!(
        count(&w),
        before + 2,
        "81 is a new value, no longer rounded to 80"
    );
    w.status_input(
        BABY,
        DeviceStatus {
            battery_pct: Some(80),
            ringer: Some(Ringer::Silent),
            ..Default::default()
        },
    );
    assert_eq!(count(&w), before + 3);
}

#[test]
fn unit_warnings_reach_the_parent_and_are_sent_only_on_change() {
    let mut w = World::connected();
    let statuses = |w: &World| -> Vec<DeviceStatus> {
        w.nodes[PARENT]
            .events
            .iter()
            .filter_map(|e| match e {
                LinkEvent::PeerStatus { status } => Some(status.clone()),
                _ => None,
            })
            .collect()
    };
    let before = statuses(&w).len();
    let warn = |v: Vec<UnitWarning>| DeviceStatus {
        unit_warnings: v,
        ..Default::default()
    };
    w.status_input(
        BABY,
        warn(vec![UnitWarning::NotCharging, UnitWarning::PageHidden]),
    );
    let got = statuses(&w);
    assert_eq!(got.len(), before + 1);
    assert_eq!(
        got.last().unwrap().unit_warnings,
        vec![UnitWarning::PageHidden, UnitWarning::NotCharging]
    );
    // Same set in another order is not a change.
    w.status_input(
        BABY,
        warn(vec![UnitWarning::PageHidden, UnitWarning::NotCharging]),
    );
    assert_eq!(statuses(&w).len(), before + 1);
    w.status_input(BABY, warn(vec![]));
    let got = statuses(&w);
    assert_eq!(got.len(), before + 2);
    assert!(got.last().unwrap().unit_warnings.is_empty());
}
