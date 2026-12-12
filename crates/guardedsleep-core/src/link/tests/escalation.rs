//! Escalation levels and the outage timing fields of the status.

use super::common::*;
use crate::invite::InviteMailbox;
use crate::link::*;
use crate::mailbox::MailboxKind;
use crate::protocol::Role;

/// A parent whose alarm level starts `alarm_after_ms` after the last sign of life.
fn started_with_alarm(alarm_after_ms: u64) -> Link {
    let mut c = cfg(Role::Parent);
    c.alarm_after_ms = alarm_after_ms;
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 1 });
    l
}

#[test]
fn escalation_levels_follow_last_alive_thresholds() {
    // spec: link-supervision/level-thresholds
    let (mut l, _) = started(Role::Parent);
    let level = |l: &mut Link, t: u64| {
        l.handle(t, LinkInput::Tick);
        l.status().unwrap().level
    };
    // Keep signaling alive so only the level logic is under test.
    assert_eq!(level(&mut l, 19_999), 0);
    assert_eq!(level(&mut l, 20_000), 1);
    assert_eq!(level(&mut l, 59_999), 1);
    assert_eq!(level(&mut l, 60_000), 2);
    assert_eq!(level(&mut l, 179_999), 2);
    assert_eq!(level(&mut l, 180_000), 3);
}

#[test]
fn outage_timing_fields_follow_the_thresholds_per_level() {
    let (mut l, _) = started(Role::Parent);
    let at = |l: &mut Link, t: u64| {
        l.handle(t, LinkInput::Tick);
        let s = l.status().unwrap();
        (s.level, s.down_since_ms, s.next_level_at_ms)
    };
    // Never connected: the run start counts as the outage start.
    assert_eq!(at(&mut l, 0), (0, Some(0), Some(20_000)));
    assert_eq!(at(&mut l, 25_000), (1, Some(0), Some(60_000)));
    assert_eq!(at(&mut l, 60_000), (2, Some(0), Some(180_000)));
    assert_eq!(at(&mut l, 180_000), (3, Some(0), None));
}

#[test]
fn outage_timing_fields_use_a_non_default_alarm_threshold() {
    let mut l = started_with_alarm(45_000);
    l.handle(25_000, LinkInput::Tick);
    let s = l.status().unwrap();
    assert_eq!((s.level, s.next_level_at_ms), (1, Some(45_000)));
}

#[test]
fn outage_timing_fields_are_none_when_acknowledged_and_status_stays_quiet_per_tick() {
    let (mut l, _) = started(Role::Parent);
    l.handle(61_000, LinkInput::Tick);
    assert_eq!(l.status().unwrap().next_level_at_ms, Some(180_000));
    // Constant within a level: ticks do not re-emit the status.
    for t in [62_000u64, 80_000, 120_000] {
        let a = l.handle(t, LinkInput::Tick);
        assert!(
            a.iter().all(|x| !matches!(
                x,
                LinkAction::Emit {
                    event: LinkEvent::Status { .. }
                }
            )),
            "{a:?}"
        );
    }
    l.handle(121_000, LinkInput::AcknowledgeAlarm);
    let s = l.status().unwrap();
    assert_eq!(s.next_level_at_ms, None);
    assert!(s.acknowledged_until.is_some());
    assert_eq!(s.down_since_ms, Some(0));
}

#[test]
fn outage_timing_fields_are_none_outside_an_outage() {
    let (mut l, _) = started(Role::Parent);
    l.handle(0, LinkInput::Stop);
    let s = l.status().unwrap();
    assert_eq!(
        (s.state, s.down_since_ms, s.next_level_at_ms),
        (LinkState::Stopped, None, None)
    );
}

#[test]
fn custom_alarm_threshold_moves_level_2() {
    let mut l = started_with_alarm(90_000);
    l.handle(89_999, LinkInput::Tick);
    assert_eq!(l.status().unwrap().level, 1);
    l.handle(90_000, LinkInput::Tick);
    assert_eq!(l.status().unwrap().level, 2);
}

#[test]
fn link_lost_is_emitted_once_per_outage() {
    let (mut l, _) = started(Role::Parent);
    let mut lost = 0;
    for t in (0..200_000).step_by(500) {
        for a in l.handle(t, LinkInput::Tick) {
            if matches!(
                a,
                LinkAction::Emit {
                    event: LinkEvent::LinkLost { .. }
                }
            ) {
                lost += 1;
            }
        }
    }
    assert_eq!(lost, 1);
}

fn parent_with(mailboxes: Vec<InviteMailbox>) -> Link {
    let mut c = cfg(Role::Parent);
    c.mailboxes = mailboxes;
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 1 });
    l.handle(61_000, LinkInput::Tick);
    l
}

fn lan_entry(url: &str) -> InviteMailbox {
    InviteMailbox {
        kind: MailboxKind::Lan,
        url: url.into(),
    }
}

#[test]
fn a_lan_only_pairing_with_nothing_joined_names_the_lan_as_unreachable() {
    // spec: offline-lan/recovery-is-impossible
    let l = parent_with(vec![lan_entry("ws://192.168.1.20:8787")]);
    let s = l.status().unwrap();
    assert_eq!(s.level, 2);
    assert_eq!(s.cause.as_deref(), Some("lan_unreachable"));
}

#[test]
fn the_lan_cause_keeps_winning_over_the_day_long_baby_hint() {
    // spec: parent-manager/baby-unit-never-reached-hint
    let mut l = parent_with(vec![lan_entry("ws://192.168.1.20:8787")]);
    l.handle(86_400_000 + 120_000, LinkInput::Tick);
    assert_eq!(
        l.status().unwrap().cause.as_deref(),
        Some("lan_unreachable"),
        "a concrete cause is never replaced by the day hint"
    );
}

#[test]
fn a_mixed_pairing_with_nothing_joined_keeps_the_server_unreachable_cause() {
    // spec: offline-lan/recovery-is-impossible
    let l = parent_with(vec![
        relay("wss://relay.test"),
        lan_entry("ws://192.168.1.20:8787"),
    ]);
    assert_eq!(
        l.status().unwrap().cause.as_deref(),
        Some("server_unreachable")
    );
}

#[test]
fn a_relay_only_pairing_keeps_the_server_unreachable_cause() {
    let l = parent_with(vec![relay("wss://relay.test")]);
    assert_eq!(
        l.status().unwrap().cause.as_deref(),
        Some("server_unreachable")
    );
}
