//! Fault alerts stay on (`rework-noise-alerting`, requirement "Fault alerts stay on"): the
//! connection levels, `LinkLost` and the baby battery warnings come out the same whatever the
//! alert setting, a pause or the soft alert window. Each run is compared with an unpaused run on
//! the default setting.

use super::alert_sequence::{NOW, Run};
use super::common::{at, clocked};
use super::pause::pause_ended;
use super::pause_end::paused_monitor;
use super::soft_window::{a_run, soft_windows};
use crate::link::*;
use crate::protocol::{DataMessage, DeviceStatus};

/// The last contact with the baby; the link is lost from here on.
const LAST_CONTACT_MS: u64 = 130_000;
/// Long enough to pass level 3 (180 s without contact).
const OUTAGE_MS: u64 = 200_000;
const OFF: ChannelPlan = ChannelPlan {
    on: false,
    delay_ms: 0,
};

/// The connection events from level 1 up and `LinkLost`, with their times.
fn connection_events(r: &Run) -> Vec<(u64, LinkEvent)> {
    r.timeline
        .iter()
        .filter(|(_, e)| match e {
            LinkEvent::Status { status } => status.level >= 1,
            LinkEvent::LinkLost { .. } => true,
            _ => false,
        })
        .cloned()
        .collect()
}

/// Contact until `LAST_CONTACT_MS`, then none until the link is at level 3.
fn lose_the_link(r: &mut Run) -> Vec<(u64, LinkEvent)> {
    r.quiet_reports_every_10_s();
    r.advance_to(LAST_CONTACT_MS);
    r.connected = false;
    r.advance_to(LAST_CONTACT_MS + OUTAGE_MS);
    let events = connection_events(r);
    assert!(
        events
            .iter()
            .any(|(_, e)| matches!(e, LinkEvent::Status { status } if status.level == 3)),
        "level 3 was reached: {events:?}"
    );
    assert!(
        events
            .iter()
            .any(|(_, e)| matches!(e, LinkEvent::LinkLost { .. })),
        "{events:?}"
    );
    events
}

/// An event without its absolute clock values, so two outages at different times compare.
fn shape(e: &LinkEvent) -> String {
    match e {
        LinkEvent::Status { status } => format!("status {} {:?}", status.level, status.cause),
        LinkEvent::LinkLost { down_ms } => format!("lost {down_ms}"),
        other => format!("{other:?}"),
    }
}

fn unpaused_default() -> Vec<(u64, LinkEvent)> {
    lose_the_link(&mut Run::quiet(&[(NOW, NOW)]))
}

#[test]
// spec: parent-alerts/connection-lost-during-a-pause-failure
fn level_3_during_a_pause_gives_the_same_connection_alarm_as_without_one() {
    let mut r = paused_monitor();
    assert_eq!(lose_the_link(&mut r), unpaused_default());
    // The weak connection does not end Quiet; it ends at its time only.
    assert_eq!(pause_ended(&r), vec![]);
}

#[test]
// spec: audio-monitoring/listen-does-not-hide-the-connection-alarm-failure
fn level_3_during_a_listen_gives_the_same_connection_alarm_as_without_one() {
    // A Listen of 60 s runs when the contact stops at 130 s; "+1 min" keeps it open across the
    // levels. The alarm must match the run without a Listen.
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.quiet_reports_every_10_s();
    r.advance_to(LAST_CONTACT_MS - 10_000);
    r.input_at(
        at(LAST_CONTACT_MS - 10_000),
        LinkInput::SetListen { enabled: true },
    );
    r.advance_to(LAST_CONTACT_MS);
    r.connected = false;
    r.advance_to(LAST_CONTACT_MS + OUTAGE_MS);
    assert_eq!(connection_events(&r), unpaused_default());
}

#[test]
// spec: parent-alerts/connection-lost-with-a-screen-only-setting-failure
fn level_3_with_a_screen_only_setting_gives_the_same_connection_alarm_as_the_default() {
    assert_eq!(
        lose_the_link(&mut Run::quiet(&[(OFF, OFF)])),
        unpaused_default()
    );
}

#[test]
// not a scenario of its own: the soft window is a third way a quiet alert style could leak in
fn level_3_inside_the_soft_window_gives_the_same_connection_alarm_as_without_one() {
    // A quiet end opened the window at about 2 minutes; the link is lost at 130 s, inside it.
    let (mut r, ended) = a_run(&[(NOW, NOW)]);
    assert!(!soft_windows(&r).is_empty());
    // The same outage, counted from the end of Quiet: the events match, shifted by that time.
    r.quiet_reports_every_10_s();
    r.advance_to(ended + LAST_CONTACT_MS);
    r.connected = false;
    r.advance_to(ended + LAST_CONTACT_MS + OUTAGE_MS);
    let from_window: Vec<_> = connection_events(&r)
        .into_iter()
        .filter(|(t, _)| *t > ended + LAST_CONTACT_MS)
        .map(|(t, e)| (t - ended, shape(&e)))
        .collect();
    let free: Vec<_> = unpaused_default()
        .into_iter()
        .filter(|(t, _)| *t > LAST_CONTACT_MS)
        .map(|(t, e)| (t, shape(&e)))
        .collect();
    assert!(!free.is_empty());
    assert_eq!(from_window, free);
}

/// The baby reports `pct` percent battery at `now` and the events of that message.
fn battery_report(r: &mut Run, pct: u8, now: u64) -> Vec<LinkEvent> {
    r.advance_to(now - 1);
    let mut out = Vec::new();
    let status = DeviceStatus {
        battery_pct: Some(pct),
        ..Default::default()
    };
    clocked(&mut r.l, at(now)).on_peer_message(DataMessage::DeviceStatus(status), &mut out);
    out.into_iter()
        .filter_map(|a| match a {
            LinkAction::Emit { event } => Some(event),
            _ => None,
        })
        .filter(|e| matches!(e, LinkEvent::LowBattery { .. }))
        .collect()
}

#[test]
// spec: parent-alerts/baby-battery-critical-during-a-pause-failure
fn a_critical_battery_during_a_pause_is_reported_as_without_one() {
    let expected = vec![LinkEvent::LowBattery {
        pct: 3,
        critical: true,
    }];
    let mut free = Run::quiet(&[(NOW, NOW)]);
    assert_eq!(battery_report(&mut free, 3, 5_000), expected);
    let mut paused = paused_monitor();
    assert_eq!(battery_report(&mut paused, 3, 5_000), expected);
}

#[test]
// spec: talk-back/battery-warning-during-the-after-talk-listen
fn a_critical_battery_during_a_listen_is_reported_as_without_one() {
    // The Listen that follows a talk is the same Listen: it neither delays nor holds back the
    // battery warning.
    let expected = vec![LinkEvent::LowBattery {
        pct: 3,
        critical: true,
    }];
    let mut listening = Run::quiet(&[(NOW, NOW)]);
    listening.input_at(at(1_000), LinkInput::SetListen { enabled: true });
    assert_eq!(battery_report(&mut listening, 3, 5_000), expected);
}
