//! Outages to the millisecond: the start of a run, the terminal state, alarms and their end.

use crate::common::*;
use crate::support::{advance_ms_to, link_refused_at_hello};
use guardedsleep_core::link::{LinkEvent, LinkInput, LinkState};

#[test]
fn a_link_without_a_peer_stays_connecting_and_reaches_level_2_at_60_s_after_the_start() {
    // spec: link-supervision/first-start
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    let start = w.now;
    advance_ms_to(&mut w, start + 59_999);
    assert_eq!(w.status(BABY).level, 1, "59 999 ms after the start");
    advance_ms_to(&mut w, start + 60_000);
    assert_eq!(w.status(BABY).level, 2, "60 000 ms after the start");
    advance_ms_to(&mut w, start + 70_000);
    let s = w.status(BABY);
    assert_eq!(s.state, LinkState::Connecting, "never reconnecting");
    assert_eq!(s.last_alive_ms, None);
    let states: Vec<LinkState> = w.nodes[BABY]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::Status { status } => Some(status.state),
            _ => None,
        })
        .collect();
    assert!(!states.contains(&LinkState::Reconnecting), "{states:?}");
}

#[test]
fn only_stop_has_an_effect_in_failed_needs_user() {
    // spec: link-supervision/terminal-state-accepts-only-stop-failure
    use guardedsleep_core::link::LinkAction;
    use guardedsleep_core::protocol::Role;
    let mut link = link_refused_at_hello(cfg(Role::Baby, &PSK_A));
    let before = link.status().unwrap().clone();
    assert_eq!(before.state, LinkState::FailedNeedsUser);
    let room = link.room_id().to_owned();
    let frames = [
        serde_json::json!({"type":"welcome","clientId":"b","roomId":room}),
        serde_json::json!({"type":"members","peers":[{"clientId":"b","role":"baby"},
            {"clientId":"p","role":"parent"}]}),
    ];
    let mut now = 3;
    let mut produced: Vec<LinkAction> = Vec::new();
    while now < 600_000 {
        produced.extend(link.handle(now, LinkInput::Tick));
        if now % 10_000 == 3 {
            produced.extend(link.handle(now, LinkInput::NetworkAvailable));
            produced.extend(link.handle(now, LinkInput::MailboxOpened { id: 0 }));
            for f in &frames {
                let bytes = f.to_string();
                produced.extend(link.handle(now, LinkInput::MailboxFrame { id: 0, bytes }));
            }
            produced.extend(link.handle(
                now,
                LinkInput::MailboxClosed {
                    id: 0,
                    reason: "x".to_owned(),
                },
            ));
        }
        now += 500;
    }
    assert_eq!(produced, Vec::<LinkAction>::new(), "no action of any input");
    assert_eq!(link.status().unwrap(), &before, "no change of state");
    link.handle(now, LinkInput::Stop);
    assert_eq!(link.status().unwrap().state, LinkState::Stopped);
}

#[test]
fn an_outage_of_ten_minutes_has_exactly_one_alarm_and_one_restoration() {
    // spec: link-supervision/one-alarm-per-outage
    for offline in [BABY, PARENT] {
        let mut w = World::connected();
        w.advance(3_000);
        let m = [w.mark(BABY), w.mark(PARENT)];
        w.set_net(offline, false);
        w.advance(600_000);
        w.set_net(offline, true);
        w.advance(60_000);
        for n in [BABY, PARENT] {
            assert_eq!(w.count_events(n, m[n], is_link_lost), 1, "lost on {n}");
            assert_eq!(w.count_events(n, m[n], is_restored), 1, "restored on {n}");
            assert_eq!(w.state(n), LinkState::Connected);
        }
    }
}

#[test]
fn a_stop_that_never_arrives_is_an_outage_with_level_2_by_last_alive_plus_62_s() {
    // spec: link-supervision/stop-notice-lost-failure
    let mut w = World::connected();
    w.advance(3_000);
    let m = w.mark(PARENT);
    w.set_net(BABY, false);
    w.stop(BABY);
    assert_eq!(w.state(BABY), LinkState::Stopped);
    let last_alive = w.status(PARENT).last_alive_ms.unwrap_or(w.now);
    let mut level2 = None;
    while w.now < last_alive + 70_000 {
        w.advance(500);
        if level2.is_none() && w.status(PARENT).level >= 2 {
            level2 = Some(w.now);
        }
    }
    let s = w.status(PARENT);
    assert_eq!(s.state, LinkState::Reconnecting);
    let last_alive = s.last_alive_ms.expect("last contact");
    let l2 = level2.expect("level 2");
    assert!(
        l2 <= last_alive + 62_000,
        "level 2 at {l2}, last contact {last_alive}"
    );
    assert_eq!(w.count_events(PARENT, m, is_link_lost), 1);
    assert_eq!(w.count_events(PARENT, m, is_peer_stopped), 0);
}

/// The parent after `after_ms` of outage of the baby, with the first acknowledgement made then.
fn acknowledged_after(after_ms: u64) -> (World, u64) {
    let mut w = World::connected();
    w.advance(3_000);
    w.set_net(BABY, false);
    let down = w.now;
    advance_ms_to(&mut w, down + after_ms);
    w.input(PARENT, LinkInput::AcknowledgeAlarm);
    let ack = w.now;
    (w, ack)
}

#[test]
fn an_acknowledged_alarm_holds_level_2_until_299_999_ms_and_is_level_3_at_300_000_ms() {
    // spec: link-supervision/parent-is-checking
    let (mut w, ack) = acknowledged_after(80_000);
    assert_eq!(w.status(PARENT).level, 2);
    advance_ms_to(&mut w, ack + 299_999);
    let s = w.status(PARENT);
    assert_eq!(
        (s.level, s.state),
        (2, LinkState::Reconnecting),
        "silent and red"
    );
    assert_eq!(s.acknowledged_until, Some(ack + 300_000));
    advance_ms_to(&mut w, ack + 300_000);
    assert_eq!(w.status(PARENT).level, 3);
}

#[test]
fn an_acknowledgement_below_level_2_produces_no_alarm_acknowledged() {
    // spec: link-supervision/acknowledge-below-level-2-failure
    let (w, _) = acknowledged_after(10_000);
    assert_eq!(w.status(PARENT).level, 0);
    assert_eq!(
        w.count_events(PARENT, 0, |e| matches!(
            e,
            LinkEvent::AlarmAcknowledged { .. }
        )),
        0
    );
    assert!(w.status(PARENT).acknowledged_until.is_none());
}

#[test]
fn a_noise_pause_does_not_delay_level_2_or_the_alarm() {
    // spec: link-supervision/snooze-never-mutes-escalation-failure
    let mut w = World::connected();
    w.advance(3_000);
    pause_for(&mut w);
    let m = w.mark(PARENT);
    w.set_net(BABY, false);
    w.advance(30_000);
    let last = w.status(PARENT).last_alive_ms.expect("last contact");
    advance_ms_to(&mut w, last + 59_999);
    assert_eq!(w.status(PARENT).level, 1);
    assert_eq!(w.count_events(PARENT, m, is_link_lost), 0);
    advance_ms_to(&mut w, last + 60_000);
    assert_eq!(w.status(PARENT).level, 2);
    assert_eq!(w.count_events(PARENT, m, is_link_lost), 1);
}

/// The parent's `down_ms` and the baby's `listen` count after the baby was offline until
/// `back_after` ms past the parent's last contact. The offset is found by calibration: the net
/// returns, then the next attempt verifies a few timer steps later.
fn recovery(back_after: u64, listening: bool) -> (Option<u64>, Vec<bool>) {
    let mut w = World::connected();
    w.advance(3_000);
    if listening {
        w.input(PARENT, LinkInput::SetListen { enabled: true });
        // Minutes enough: the resume depends on the time the Listen has left, not on the outage.
        for _ in 0..4 {
            w.input(PARENT, LinkInput::ExtendListen);
        }
    }
    w.set_net(BABY, false);
    w.advance(30_000);
    let last = w.status(PARENT).last_alive_ms.expect("last contact");
    advance_ms_to(&mut w, last + back_after);
    w.set_net(BABY, true);
    w.advance(120_000);
    let down = w.nodes[PARENT].events.iter().find_map(|e| match e {
        LinkEvent::LinkRestored { down_ms } => Some(*down_ms),
        _ => None,
    });
    (down, w.nodes[BABY].mic_calls.clone())
}

/// The `back_after` whose recovery reports exactly `target` as `down_ms`.
fn back_after_for(target: u64) -> u64 {
    let mut back_after = target;
    for _ in 0..6 {
        let (down, _) = recovery(back_after, false);
        let down = down.expect("restored");
        if down == target {
            return back_after;
        }
        back_after = (back_after + target).saturating_sub(down);
    }
    panic!("no offset reports down_ms {target}");
}

#[test]
fn the_restored_event_reports_the_time_from_last_alive_to_the_verification() {
    // spec: link-supervision/restored-reports-down-time
    let back_after = back_after_for(97_500);
    let (down, _) = recovery(back_after, false);
    assert_eq!(down, Some(97_500));
}

#[test]
fn listening_resumes_after_a_down_time_of_59_999_ms_and_of_60_000_ms_while_time_is_left() {
    // spec: link-supervision/60-second-boundary
    let resumed = |target: u64| {
        let back_after = back_after_for(target);
        let (down, mic) = recovery(back_after, true);
        assert_eq!(down, Some(target));
        mic
    };
    assert_eq!(
        resumed(59_999),
        vec![true, false, true],
        "listening resumes"
    );
    assert_eq!(
        resumed(60_000),
        vec![true, false, true],
        "no 60 s cut-off any more: the Listen timer decides"
    );
}

/// The parent's missed-events report after the baby's samples had a gap of `gap_ms`.
fn complete_with_a_gap_of(gap_ms: u64) -> bool {
    let mut w = World::connected();
    w.advance(3_000);
    w.set_net(BABY, false);
    let sample = |w: &mut World, ms: u64| {
        w.input(BABY, LinkInput::AudioLevel { rms: 0.01 });
        w.advance_by(ms, ms.min(500));
    };
    for _ in 0..20 {
        sample(&mut w, 1_000);
    }
    sample(&mut w, gap_ms);
    w.set_net(BABY, true);
    for _ in 0..60 {
        sample(&mut w, 1_000);
    }
    w.nodes[PARENT]
        .events
        .iter()
        .find_map(|e| match e {
            LinkEvent::MissedEvents { complete, .. } => Some(*complete),
            _ => None,
        })
        .expect("a missed-events report")
}

#[test]
fn a_sample_gap_of_2_000_ms_is_complete_and_2_001_ms_is_not() {
    // spec: link-supervision/audio-gap-boundary-failure
    assert!(complete_with_a_gap_of(2_000), "2 000 ms");
    assert!(!complete_with_a_gap_of(2_001), "2 001 ms");
}

#[test]
fn a_wall_clock_jump_of_an_hour_changes_nothing_on_a_verified_link() {
    // spec: link-supervision/wall-clock-jumps-by-an-hour
    for (who, delta) in [
        (BABY, 3_600i64),
        (BABY, -3_600),
        (PARENT, 3_600),
        (PARENT, -3_600),
    ] {
        let mut w = World::connected();
        let base = 1_800_000_000u64;
        w.input(who, LinkInput::WallClock { unix_s: base });
        w.advance(5_000);
        let m = w.mark(who);
        let opens = [BABY, PARENT].map(|n| w.nodes[n].open_signaling_calls);
        let level = w.status(who).level;
        w.input(
            who,
            LinkInput::WallClock {
                unix_s: base.checked_add_signed(delta).expect("in range"),
            },
        );
        w.advance(120_000);
        let case = format!("device {who}, {delta} s");
        assert_eq!(w.state(who), LinkState::Connected, "{case}");
        assert_eq!(w.status(who).level, level, "{case}");
        // Heartbeats keep arriving; nothing else is reported. The test feeds no capture buffers,
        // so the baby's `mic_silent` status after 30 s is expected too (`fix-field-test-audio`).
        let others: Vec<_> = (w.events_since(who, m).iter())
            .filter(|e| {
                !matches!(
                    e,
                    LinkEvent::PeerHeartbeat { .. } | LinkEvent::PeerStatus { .. }
                )
            })
            .collect();
        assert!(others.is_empty(), "{case}: {others:?}");
        assert_eq!(
            opens,
            [BABY, PARENT].map(|n| w.nodes[n].open_signaling_calls),
            "{case}"
        );
        assert_eq!(w.state(BABY), LinkState::Connected, "{case}");
        assert_eq!(w.state(PARENT), LinkState::Connected, "{case}");
    }
}
