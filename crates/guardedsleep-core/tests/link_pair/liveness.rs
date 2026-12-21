//! Outages, alarm levels, time jumps, the last contact and the acknowledgement.

use crate::common::*;
use crate::support::{advance_ms_to, hb};
use guardedsleep_core::link::{LinkEvent, LinkInput, LinkState};

fn outage_of(who: usize, secs: u64) -> (World, u8, u8) {
    let mut w = World::connected();
    w.advance(3_000);
    w.reset_max_level(BABY);
    w.reset_max_level(PARENT);
    w.set_net(who, false);
    w.advance(secs * 1_000);
    w.set_net(who, true);
    let (lb, lp) = (w.nodes[BABY].max_level, w.nodes[PARENT].max_level);
    w.advance(40_000);
    (w, lb, lp)
}

#[test]
fn outage_of_20s_never_reaches_level_2_and_recovers() {
    for who in [BABY, PARENT] {
        let (w, lb, lp) = outage_of(who, 20);
        assert!(lb < 2 && lp < 2, "levels {lb}/{lp} when {who} was offline");
        assert_eq!(w.state(BABY), LinkState::Connected);
        assert_eq!(w.state(PARENT), LinkState::Connected);
        assert_eq!(w.count_events(PARENT, 0, is_link_lost), 0);
        assert_eq!(w.count_events(BABY, 0, is_link_lost), 0);
    }
}

#[test]
fn outage_of_90s_raises_level_2_then_restores() {
    // spec: link-supervision/long-outage
    for who in [BABY, PARENT] {
        let mut w = World::connected();
        w.advance(3_000);
        let t_down = w.now;
        let m = w.mark(PARENT);
        w.set_net(who, false);
        let mut level2_at = None;
        while w.now < t_down + 90_000 {
            w.advance(500);
            if level2_at.is_none() && w.status(PARENT).level >= 2 {
                level2_at = Some(w.now);
            }
        }
        let l2 = level2_at.expect("parent reached level 2");
        let last_alive = w
            .status(PARENT)
            .last_alive_ms
            .expect("last contact is known");
        assert!(
            l2 <= last_alive + 62_000,
            "level 2 at {l2}, last contact {last_alive}"
        );
        // The parent's last sign of life is at most one heartbeat before the outage started.
        assert!(
            l2 - t_down <= 60_000 + 2_000,
            "level 2 after {} ms (offline: {who})",
            l2 - t_down
        );
        assert_eq!(
            w.count_events(PARENT, m, is_link_lost),
            1,
            "alarm raised once"
        );
        assert_eq!(w.status(PARENT).state, LinkState::Reconnecting);
        w.set_net(who, true);
        w.advance(30_000);
        assert_eq!(w.state(PARENT), LinkState::Connected);
        assert_eq!(w.state(BABY), LinkState::Connected);
        let restored: Vec<u64> = w
            .events_since(PARENT, m)
            .iter()
            .filter_map(|e| match e {
                LinkEvent::LinkRestored { down_ms } => Some(*down_ms),
                _ => None,
            })
            .collect();
        assert_eq!(restored.len(), 1);
        assert!(restored[0] >= 85_000, "down_ms {}", restored[0]);
        assert_eq!(w.status(PARENT).level, 0);
    }
}

#[test]
fn level_1_between_20_and_60_seconds_and_no_link_lost() {
    // spec: link-supervision/grey-zone
    let mut w = World::connected();
    w.reset_max_level(PARENT);
    w.set_net(BABY, false);
    w.advance(45_000);
    assert_eq!(w.status(PARENT).level, 1);
    assert_eq!(w.count_events(PARENT, 0, is_link_lost), 0);
    w.set_net(BABY, true);
    w.advance(30_000);
    assert_eq!(w.count_events(PARENT, 0, is_restored), 1);
}

#[test]
fn level_3_after_180_seconds() {
    let mut w = World::connected();
    w.set_net(BABY, false);
    let t0 = w.now;
    w.advance(200_000);
    assert_eq!(w.status(PARENT).level, 3);
    assert!(w.now - t0 >= 180_000);
}

#[test]
fn level_3_is_reached_at_180s_after_last_alive() {
    let mut w = World::connected();
    w.set_net(BABY, false);
    w.advance(170_000);
    assert_eq!(w.status(PARENT).level, 2);
    w.advance(20_000);
    assert_eq!(w.status(PARENT).level, 3);
}

#[test]
fn listen_intent_is_resent_after_a_short_outage_and_reset_after_a_long_one() {
    // spec: link-supervision/listen-mode-after-a-short-outage
    // spec: link-supervision/listen-mode-after-a-long-outage-failure
    let listen_texts = |w: &World| w.nodes[BABY].mic_calls.iter().filter(|e| **e).count();
    // Short outage: the baby receives `listen` again and keeps the mic on.
    let mut w = World::connected();
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    // One extra minute: the Listen has time left when the link is back (one core timer).
    w.input(PARENT, LinkInput::ExtendListen);
    assert_eq!(w.nodes[BABY].mic_calls, vec![true]);
    w.set_net(BABY, false);
    w.advance(30_000);
    assert_eq!(
        w.nodes[BABY].mic_calls,
        vec![true, false],
        "mic off while detached"
    );
    w.set_net(BABY, true);
    w.advance(30_000);
    assert_eq!(w.nodes[BABY].mic_calls.last(), Some(&true));
    assert_eq!(listen_texts(&w), 2);
    assert_eq!(
        w.count_events(PARENT, 0, |e| matches!(e, LinkEvent::ListenChanged { .. })),
        0
    );

    // Long outage: the intent is reset and announced.
    let mut w = World::connected();
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    w.outage(BABY, 90_000, 30_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(
        w.count_events(PARENT, 0, |e| matches!(
            e,
            LinkEvent::ListenChanged { enabled: false }
        )),
        1
    );
    assert_eq!(w.nodes[BABY].mic_calls.last(), Some(&false));
}

#[test]
fn the_baby_is_told_when_the_parent_listens_and_when_the_intent_is_reset() {
    let listen_changes = |w: &World, mark: usize| -> Vec<bool> {
        w.events_since(BABY, mark)
            .iter()
            .filter_map(|e| match e {
                LinkEvent::ListenChanged { enabled } => Some(*enabled),
                _ => None,
            })
            .collect()
    };
    let mut w = World::connected();
    let m = w.mark(BABY);
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    assert_eq!(listen_changes(&w, m), vec![true]);
    // The same intent again is no change.
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    assert_eq!(listen_changes(&w, m), vec![true]);
    w.input(PARENT, LinkInput::SetListen { enabled: false });
    assert_eq!(listen_changes(&w, m), vec![true, false]);
    // Nothing is announced for a baby that was not listened to when the link drops.
    w.set_net(BABY, false);
    w.advance(40_000);
    assert_eq!(listen_changes(&w, m), vec![true, false]);
    w.set_net(BABY, true);
    w.advance(30_000);
    assert_eq!(w.state(BABY), LinkState::Connected);

    // A lost link resets the intent on the baby, and a re-sent one shows again after recovery.
    let m = w.mark(BABY);
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    w.input(PARENT, LinkInput::ExtendListen);
    assert_eq!(listen_changes(&w, m), vec![true]);
    w.set_net(BABY, false);
    w.advance(30_000);
    assert_eq!(
        listen_changes(&w, m),
        vec![true, false],
        "reset by the loss"
    );
    w.set_net(BABY, true);
    w.advance(30_000);
    assert_eq!(
        listen_changes(&w, m),
        vec![true, false, true],
        "the parent re-sent its intent after a short outage"
    );
    // The parent side is unchanged: it hears nothing about its own request.
    assert_eq!(
        w.count_events(PARENT, 0, |e| matches!(e, LinkEvent::ListenChanged { .. })),
        0
    );
}

#[test]
fn time_jump_of_ten_minutes_without_peer_loss_keeps_the_attempt() {
    // spec: link-supervision/ten-minute-doze-gap
    let mut w = World::connected();
    let handle = w.nodes[BABY].link.live_attempt().unwrap();
    let parent_handle = w.nodes[PARENT].link.live_attempt().unwrap();
    w.jump(600_000);
    // Traffic that arrived while the phones slept is processed before the first tick (fed
    // straight into the links so the signaling reconnect of one phone cannot interleave).
    for (n, attempt) in [(BABY, handle), (PARENT, parent_handle)] {
        let _ = w.nodes[n].link.handle(
            w.now,
            LinkInput::AttemptDataMessage {
                attempt,
                text: hb(1),
            },
        );
    }
    w.advance(5_000);
    assert_eq!(w.nodes[BABY].link.live_attempt(), Some(handle));
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.count_events(PARENT, 0, is_link_lost), 0);
}

#[test]
fn time_jump_of_ten_minutes_with_peer_loss_alarms_and_recovers() {
    // spec: link-supervision/ten-minute-doze-gap-peer-gone-failure
    let mut w = World::connected();
    w.jump(600_000);
    let m = w.mark(PARENT);
    w.advance(5_000);
    assert_eq!(w.count_events(PARENT, m, is_link_lost), 1);
    let down = w
        .events_since(PARENT, m)
        .iter()
        .find_map(|e| match e {
            LinkEvent::LinkRestored { down_ms } => Some(*down_ms),
            _ => None,
        })
        .expect("restored after the jump");
    assert!(down >= 590_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    // Level 3 was reached on the very first tick after the jump.
    assert!(w.nodes[PARENT].max_level >= 3);
}

#[test]
fn clock_never_runs_backwards() {
    // spec: link-supervision/clock-runs-backwards-failure
    let mut w = World::connected();
    let t = w.now;
    w.now = t - 4_000;
    w.advance(500);
    assert_eq!(w.state(PARENT), LinkState::Connected);
}

#[test]
fn status_carries_the_monotonic_time_of_the_last_contact_only_while_disconnected() {
    // spec: link-supervision/last-contact-during-an-outage
    let mut w = World::connected();
    assert_eq!(w.status(PARENT).last_alive_ms, None);
    w.advance(12_000);
    w.set_net(BABY, false);
    w.advance(40_000);
    let s = w.status(PARENT);
    assert_eq!(s.state, LinkState::Reconnecting);
    let last = s.last_alive_ms.expect("last contact is known");
    // Heartbeats every 10 s: the last one arrived within one interval before the outage.
    assert!(
        last <= 12_000 + 5_000 && last + 10_000 + 500 >= 17_000,
        "{last}"
    );
    for _ in 0..3 {
        w.advance(20_000);
        assert_eq!(w.status(PARENT).state, LinkState::Reconnecting);
        assert_eq!(
            w.status(PARENT).last_alive_ms,
            Some(last),
            "stable during the outage"
        );
    }
    w.set_net(BABY, true);
    w.advance(30_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.status(PARENT).last_alive_ms, None);
}

#[test]
fn acknowledge_mutes_for_five_minutes_then_jumps_to_level_3() {
    // spec: link-supervision/acknowledge-below-level-2-failure
    let mut w = World::connected();
    w.set_net(BABY, false);
    w.advance(10_000);
    // Below level 2 the acknowledgement is ignored.
    w.input(PARENT, LinkInput::AcknowledgeAlarm);
    assert!(
        !w.nodes[PARENT]
            .events
            .iter()
            .any(|e| matches!(e, LinkEvent::AlarmAcknowledged { .. }))
    );
    w.advance(70_000);
    let s = w.status(PARENT);
    assert_eq!(s.level, 2);
    assert!(s.acknowledged_until.is_none());
    let t_ack = w.now;
    w.input(PARENT, LinkInput::AcknowledgeAlarm);
    let until = match w.nodes[PARENT].events.iter().rev().find_map(|e| match e {
        LinkEvent::AlarmAcknowledged { until_ms } => Some(*until_ms),
        _ => None,
    }) {
        Some(u) => u,
        None => panic!("no ack event"),
    };
    assert_eq!(until, t_ack + 300_000);
    assert_eq!(w.status(PARENT).acknowledged_until, Some(until));
    assert_eq!(w.status(PARENT).level, 2);
    // Natural level 3 would arrive at 180 s after last alive; the acknowledgement holds it at 2.
    w.advance(200_000);
    let s = w.status(PARENT);
    assert_eq!(s.level, 2, "still acknowledged");
    assert_eq!(s.state, LinkState::Reconnecting);
    // A second acknowledgement inside the window changes nothing.
    w.input(PARENT, LinkInput::AcknowledgeAlarm);
    assert_eq!(w.status(PARENT).acknowledged_until, Some(until));
    // At ack + 5 min the level becomes 3 immediately.
    while w.now < until - 500 {
        w.advance(500);
    }
    assert_eq!(w.status(PARENT).level, 2);
    w.advance(1_000);
    let s = w.status(PARENT);
    assert_eq!(s.level, 3);
    assert!(s.acknowledged_until.is_none());
}

#[test]
fn acknowledgement_is_cleared_on_recovery() {
    // spec: link-supervision/acknowledgment-cleared-on-recovery
    let mut w = World::connected();
    w.set_net(BABY, false);
    w.advance(75_000);
    w.input(PARENT, LinkInput::AcknowledgeAlarm);
    assert!(w.status(PARENT).acknowledged_until.is_some());
    w.set_net(BABY, true);
    w.advance(30_000);
    let s = w.status(PARENT);
    assert_eq!(s.state, LinkState::Connected);
    assert!(s.acknowledged_until.is_none());
    // A new outage starts without an acknowledgement: level 2 at 60 s after the last contact.
    w.set_net(BABY, false);
    w.advance(30_000);
    let last = w
        .status(PARENT)
        .last_alive_ms
        .expect("last contact is known while disconnected");
    advance_ms_to(&mut w, last + 59_999);
    assert!(
        w.status(PARENT).level < 2,
        "level 2 not before the alarm time"
    );
    advance_ms_to(&mut w, last + 60_000);
    assert!(w.status(PARENT).acknowledged_until.is_none());
    assert_eq!(w.status(PARENT).level, 2);
}

#[test]
fn only_the_parent_can_acknowledge() {
    // spec: link-supervision/acknowledge-on-the-baby
    let mut w = World::connected();
    w.set_net(PARENT, false);
    w.advance(80_000);
    w.input(BABY, LinkInput::AcknowledgeAlarm);
    assert!(w.status(BABY).acknowledged_until.is_none());
}
