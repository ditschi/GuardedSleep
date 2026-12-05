//! The core's one end-of-event rule: `continued` and `event_id` on alerts, `NoiseEnded` on every
//! end path, one expiry predicate (design D1 of `complete-scenarios-parent-alerts`).

use super::common::*;
use crate::link::*;
use crate::protocol::{DataMessage, Role};
use crate::time::MonoMs;

fn parent() -> Link {
    started(Role::Parent).0
}

fn events(actions: Vec<LinkAction>) -> Vec<LinkEvent> {
    actions
        .into_iter()
        .filter_map(|a| match a {
            LinkAction::Emit { event } => Some(event),
            _ => None,
        })
        .collect()
}

fn send(l: &mut Link, now: MonoMs, msg: DataMessage) -> Vec<LinkEvent> {
    let mut out = Vec::new();
    clocked(l, now).on_peer_message(msg, &mut out);
    events(out)
}

fn alert_message(now: MonoMs, probe: bool) -> DataMessage {
    DataMessage::NoiseAlert {
        rms: 0.5,
        t: now.as_millis() as f64,
        probe,
    }
}

fn noise(l: &mut Link, now: MonoMs) -> Vec<LinkEvent> {
    send(l, now, alert_message(now, false))
}

fn probe(l: &mut Link, now: MonoMs) -> Vec<LinkEvent> {
    send(l, now, alert_message(now, true))
}

/// A heartbeat that reports loud, with the level shown or hidden.
fn loud_heartbeat(l: &mut Link, now: MonoMs, shown: bool) -> Vec<LinkEvent> {
    let msg = DataMessage::Heartbeat {
        t: now.as_millis() as f64,
        seq: 1,
        battery: None,
        rms: shown.then_some(0.5),
        loud: true,
        active: false,
    };
    send(l, now, msg)
}

fn tick(l: &mut Link, now: MonoMs) -> Vec<LinkEvent> {
    events(l.handle(now.as_millis(), LinkInput::Tick))
}

/// The `(event_id, continued)` of the one alert in `evs`.
fn alert_of(evs: &[LinkEvent]) -> (u64, bool) {
    let found: Vec<_> = evs
        .iter()
        .filter_map(|e| match e {
            LinkEvent::NoiseAlert {
                event_id,
                continued,
                ..
            } => Some((*event_id, *continued)),
            _ => None,
        })
        .collect();
    assert_eq!(found.len(), 1, "{evs:?}");
    found[0]
}

fn ended_of(evs: &[LinkEvent]) -> Vec<(u64, u64, u64, bool)> {
    evs.iter()
        .filter_map(|e| match e {
            LinkEvent::NoiseEnded {
                event_id,
                last_loud_ms,
                ended_ms,
                reacted,
            } => Some((*event_id, *last_loud_ms, *ended_ms, *reacted)),
            _ => None,
        })
        .collect()
}

fn escalated(evs: &[LinkEvent]) -> usize {
    evs.iter()
        .filter(|e| matches!(e, LinkEvent::NoiseEscalated { .. }))
        .count()
}

#[test]
fn alerts_carry_a_counting_event_id_and_continued() {
    let mut l = parent();
    let first = alert_of(&noise(&mut l, at(0)));
    assert!(!first.1);
    let again = alert_of(&noise(&mut l, at(60_000)));
    assert_eq!(again, (first.0, true));
}

#[test]
fn a_probe_alert_reports_whether_an_event_runs_and_starts_none() {
    let mut l = parent();
    let idle = alert_of(&probe(&mut l, at(0)));
    assert!(!idle.1);
    assert!(l.watch.event.is_none());
    alert_of(&noise(&mut l, at(1_000)));
    let probe = alert_of(&probe(&mut l, at(2_000)));
    assert!(probe.1);
}

#[test]
fn a_snoozed_alert_carries_continued_too() {
    let mut l = parent();
    l.handle(
        0,
        LinkInput::SetSnooze {
            until_ms: Some(1_000_000),
        },
    );
    assert!(!alert_of(&noise(&mut l, at(0))).1);
    assert!(alert_of(&noise(&mut l, at(10_000))).1);
}

#[test]
fn noise_at_120_000_ms_without_a_tick_ends_the_old_event_and_starts_a_new_one() {
    // spec: parent-alerts/noise-after-the-event-ended-failure
    let mut l = parent();
    let (id, _) = alert_of(&noise(&mut l, at(0)));
    let evs = noise(&mut l, at(120_000));
    assert_eq!(ended_of(&evs), vec![(id, 0, 120_000, false)]);
    assert_eq!(alert_of(&evs), (id + 1, false));
    let ended_at = evs
        .iter()
        .position(|e| matches!(e, LinkEvent::NoiseEnded { .. }));
    let alert_at = evs
        .iter()
        .position(|e| matches!(e, LinkEvent::NoiseAlert { .. }));
    assert!(ended_at < alert_at, "NoiseEnded comes first: {evs:?}");
}

#[test]
fn noise_at_239_000_ms_starts_a_new_event_with_a_fresh_escalation() {
    // spec: parent-alerts/noise-after-the-event-ended-failure
    let mut l = parent();
    l.handle(
        0,
        LinkInput::SetNoiseEscalation {
            after_ms: Some(30_000),
        },
    );
    let (id, _) = alert_of(&noise(&mut l, at(0)));
    assert_eq!(escalated(&tick(&mut l, at(30_000))), 1);
    let ended = tick(&mut l, at(120_000));
    assert_eq!(ended_of(&ended), vec![(id, 0, 120_000, false)]);
    let evs = noise(&mut l, at(239_000));
    assert_eq!(alert_of(&evs), (id + 1, false));
    assert_eq!(escalated(&tick(&mut l, at(269_000))), 1);
}

#[test]
fn housekeeping_ends_a_quiet_event_with_its_times() {
    let mut l = parent();
    let (id, _) = alert_of(&noise(&mut l, at(0)));
    assert!(ended_of(&tick(&mut l, at(119_999))).is_empty());
    assert_eq!(
        ended_of(&tick(&mut l, at(120_000))),
        vec![(id, 0, 120_000, false)]
    );
    assert!(ended_of(&tick(&mut l, at(121_000))).is_empty());
}

#[test]
fn an_acknowledged_event_ends_as_reacted() {
    let mut l = parent();
    let (id, _) = alert_of(&noise(&mut l, at(0)));
    l.handle(1_000, LinkInput::AcknowledgeNoise);
    assert_eq!(
        ended_of(&tick(&mut l, at(120_000))),
        vec![(id, 0, 120_000, true)]
    );
}

#[test]
fn a_quiet_snoozed_event_cleared_by_the_snooze_end_emits_noise_ended() {
    let mut l = parent();
    l.handle(
        0,
        LinkInput::SetSnooze {
            until_ms: Some(1_000_000),
        },
    );
    let (id, _) = alert_of(&noise(&mut l, at(0)));
    let evs = events(l.handle(20_000, LinkInput::SetSnooze { until_ms: None }));
    let ended = ended_of(&evs);
    assert_eq!(ended.len(), 1, "{evs:?}");
    assert_eq!((ended[0].0, ended[0].1, ended[0].3), (id, 0, true));
    assert!(l.watch.event.is_none());
}

#[test]
fn a_loud_snooze_end_keeps_the_event_running_without_noise_ended() {
    let mut l = parent();
    l.handle(
        0,
        LinkInput::SetSnooze {
            until_ms: Some(1_000_000),
        },
    );
    alert_of(&noise(&mut l, at(0)));
    let evs = events(l.handle(1_000, LinkInput::SetSnooze { until_ms: None }));
    assert!(ended_of(&evs).is_empty(), "{evs:?}");
    assert!(l.watch.event.is_some());
}

#[test]
fn a_loud_heartbeat_at_125_s_ends_an_expired_event_and_does_not_revive_it() {
    let mut l = parent();
    let (id, _) = alert_of(&noise(&mut l, at(0)));
    let hb = loud_heartbeat(&mut l, at(125_000), true);
    assert_eq!(ended_of(&hb), vec![(id, 0, 125_000, false)]);
    assert!(l.watch.event.is_none(), "a heartbeat starts no event");
    let evs = noise(&mut l, at(130_000));
    assert!(ended_of(&evs).is_empty(), "{evs:?}");
    assert_eq!(alert_of(&evs), (id + 1, false));
}

#[test]
fn a_late_tick_ends_the_event_at_the_core_clock() {
    let mut l = parent();
    let (id, _) = alert_of(&noise(&mut l, at(0)));
    assert_eq!(
        ended_of(&tick(&mut l, at(150_000))),
        vec![(id, 0, 150_000, false)]
    );
}

#[test]
fn a_loud_heartbeat_with_a_hidden_level_extends_the_event() {
    let mut l = parent();
    let (id, _) = alert_of(&noise(&mut l, at(0)));
    loud_heartbeat(&mut l, at(100_000), false);
    let evs = noise(&mut l, at(200_000));
    assert!(ended_of(&evs).is_empty(), "{evs:?}");
    assert_eq!(alert_of(&evs), (id, true));
}
