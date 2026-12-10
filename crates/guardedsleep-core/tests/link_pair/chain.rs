//! The not-connected chain and the first-connection rules (change `quiet-until-first-connection`,
//! slice 1): a link that was never verified stays at level 1, runs the chain and ends it on the
//! first connection.

use crate::common::*;
use guardedsleep_core::link::{ChainToneKind, LinkEvent, LinkInput, LinkState};
use guardedsleep_core::protocol::Role;

/// What the platform would act on, stamped with the time of the tick that produced it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Soft,
    Urgent,
    Prompt,
    Chime,
    Lost,
}

/// Steps 250 ms at a time for `ms` and returns the chain events of node `n` with their time.
fn watch(w: &mut World, n: usize, ms: u64) -> Vec<(u64, Mark)> {
    let end = w.now + ms;
    let mut out = Vec::new();
    while w.now < end {
        let mark = w.mark(n);
        w.advance_by(250, 250);
        for e in w.events_since(n, mark) {
            let m = match e {
                LinkEvent::ChainTone {
                    tone: ChainToneKind::Soft,
                } => Mark::Soft,
                LinkEvent::ChainTone {
                    tone: ChainToneKind::Urgent,
                } => Mark::Urgent,
                LinkEvent::ChainPrompt => Mark::Prompt,
                LinkEvent::ConnectedChime => Mark::Chime,
                LinkEvent::LinkLost { .. } => Mark::Lost,
                _ => continue,
            };
            out.push((w.now, m));
        }
    }
    out
}

fn of(marks: &[(u64, Mark)], kind: Mark) -> Vec<u64> {
    marks
        .iter()
        .filter(|(_, m)| *m == kind)
        .map(|(t, _)| *t)
        .collect()
}

/// The slots (in seconds from the chain start) at which the tick of 250 ms resolution must have
/// seen the event: `slot <= seen < slot + 250 ms`.
fn assert_slots(seen: &[u64], t0: u64, slots_s: &[u64], what: &str) {
    let want: Vec<u64> = slots_s.iter().map(|s| t0 + s * 1_000).collect();
    assert_eq!(seen.len(), want.len(), "{what}: {seen:?} vs {want:?}");
    for (s, w) in seen.iter().zip(&want) {
        assert!((*w..*w + 250).contains(s), "{what}: {s} for the slot {w}");
    }
}

const SOFT_SLOTS_S: [u64; 13] = [15, 30, 45, 60, 75, 90, 105, 120, 150, 180, 210, 240, 270];

/// A parent that monitors alone: the baby device is not started.
fn lonely_parent() -> (World, u64) {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(PARENT, 2);
    let t0 = w.now;
    (w, t0)
}

fn connected_pair() -> World {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.connect_pair();
    w
}

fn chain_events(w: &World, n: usize, mark: usize) -> usize {
    w.count_events(n, mark, |e| {
        matches!(e, LinkEvent::ChainTone { .. } | LinkEvent::ChainPrompt)
    })
}

#[test]
fn a_never_connected_link_runs_the_chain_and_stays_at_level_1() {
    // spec: link-supervision/baby-device-not-started
    let (mut w, t0) = lonely_parent();
    let marks = watch(&mut w, PARENT, 331_000);
    assert_slots(&of(&marks, Mark::Soft), t0, &SOFT_SLOTS_S, "soft tones");
    assert_slots(&of(&marks, Mark::Urgent), t0, &[300, 330], "urgent tones");
    assert_slots(&of(&marks, Mark::Prompt), t0, &[300], "prompt");
    assert!(of(&marks, Mark::Lost).is_empty(), "never link_lost");
    assert_eq!(w.status(PARENT).level, 1);
    assert_eq!(w.nodes[PARENT].max_level, 1, "never level 2 or 3");
    assert_eq!(w.state(PARENT), LinkState::Connecting);
}

#[test]
fn a_baby_whose_parent_never_arrives_escalates_without_the_chain() {
    // spec: link-supervision/parent-device-never-arrives-at-the-baby
    // The level 1 cap before a first connection is the parent's: the baby never sounds.
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 2);
    let mark = w.mark(BABY);
    watch(&mut w, BABY, 600_000);
    assert_eq!(w.status(BABY).level, 3);
    assert_eq!(chain_events(&w, BABY, mark), 0, "no chain on the baby");
    assert_eq!(w.state(BABY), LinkState::Connecting);
}

#[test]
fn a_never_connected_link_raises_level_1_at_20_seconds() {
    // spec: link-supervision/baby-device-not-started
    let (mut w, t0) = lonely_parent();
    w.advance(19_500);
    assert_eq!(w.status(PARENT).level, 0, "no level before 20 s");
    w.advance(1_000);
    assert!(w.now - t0 >= 20_000);
    assert_eq!(w.status(PARENT).level, 1);
}

#[test]
fn keep_trying_restarts_the_chain_without_touching_the_transport() {
    // spec: link-supervision/keep-trying-restarts-the-chain
    let (mut w, t0) = lonely_parent();
    watch(&mut w, PARENT, 320_000);
    let attempts = w.live_attempts(PARENT);
    let restart = w.now;
    assert_eq!(restart, t0 + 320_000);
    w.input(PARENT, LinkInput::KeepTrying);
    let marks = watch(&mut w, PARENT, 301_000);
    // Soft at 335 s and 350 s of the run, then the whole soft series, urgent and prompt at 620 s.
    assert_slots(
        &of(&marks, Mark::Soft),
        restart,
        &SOFT_SLOTS_S,
        "soft after the restart",
    );
    assert_slots(
        &of(&marks, Mark::Urgent),
        restart,
        &[300],
        "urgent at 620 s",
    );
    assert_slots(
        &of(&marks, Mark::Prompt),
        restart,
        &[300],
        "prompt at 620 s",
    );
    assert_eq!(
        w.live_attempts(PARENT),
        attempts,
        "the transport is untouched"
    );
    assert_eq!(w.status(PARENT).level, 1, "the level timers are untouched");
    assert_eq!(w.nodes[PARENT].max_level, 1);
}

#[test]
fn the_urgent_tone_repeats_every_30_s_until_an_action_and_never_softens() {
    // spec: link-supervision/urgent-tone-repeats-until-an-action
    let (mut w, t0) = lonely_parent();
    let marks = watch(&mut w, PARENT, 391_000);
    assert_slots(
        &of(&marks, Mark::Urgent),
        t0,
        &[300, 330, 360, 390],
        "urgent tones",
    );
    assert_slots(&of(&marks, Mark::Prompt), t0, &[300], "one prompt");
    let late_soft = of(&marks, Mark::Soft)
        .iter()
        .filter(|t| **t > t0 + 300_000)
        .count();
    assert_eq!(late_soft, 0, "no soft tone after the urgent one");
}

#[test]
fn a_time_jump_yields_one_catch_up_event_and_then_the_next_slot() {
    // spec: link-supervision/doze-jump-in-the-chain
    let (mut w, t0) = lonely_parent();
    watch(&mut w, PARENT, 60_000);
    w.jump(1_800_000);
    let marks = watch(&mut w, PARENT, 250);
    let burst: Vec<_> = marks
        .iter()
        .filter(|(_, m)| matches!(m, Mark::Soft | Mark::Urgent))
        .collect();
    assert_eq!(burst.len(), 1, "one catch-up tone, not a burst: {marks:?}");
    // The next event is the next 30 s slot after now, counted from the chain start.
    let after = watch(&mut w, PARENT, 31_000);
    let tones: Vec<u64> = after
        .iter()
        .filter(|(_, m)| matches!(m, Mark::Soft | Mark::Urgent))
        .map(|(t, _)| *t)
        .collect();
    let next_slot = t0 + ((w.now - 31_000 - t0) / 30_000 + 1) * 30_000;
    assert_eq!(tones.len(), 1, "{tones:?}");
    assert!(
        (next_slot..next_slot + 250).contains(&tones[0]),
        "{tones:?} vs {next_slot}"
    );
}

#[test]
fn keep_trying_and_stop_after_a_connection_never_restart_the_chain() {
    // spec: link-supervision/stale-prompt-after-connecting
    let (mut w, _) = lonely_parent();
    watch(&mut w, PARENT, 310_000);
    assert_eq!(
        w.count_events(PARENT, 0, |e| matches!(e, LinkEvent::ChainPrompt)),
        1
    );
    // The baby device starts late; the pair connects while the prompt is still open.
    w.start(BABY, 1);
    watch(&mut w, PARENT, 10_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    let mark = w.mark(PARENT);
    w.input(PARENT, LinkInput::KeepTrying);
    watch(&mut w, PARENT, 120_000);
    assert_eq!(
        chain_events(&w, PARENT, mark),
        0,
        "no chain after the connection"
    );
    assert_eq!(w.state(PARENT), LinkState::Connected);
}

#[test]
fn connecting_at_7_minutes_ends_the_chain_with_one_chime() {
    // spec: link-supervision/connected-later
    let (mut w, _) = lonely_parent();
    watch(&mut w, PARENT, 420_000);
    w.start(BABY, 1);
    let mark = w.mark(PARENT);
    let marks = watch(&mut w, PARENT, 120_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(
        chain_events(&w, PARENT, mark),
        0,
        "the chain ended: {marks:?}"
    );
    assert_eq!(of(&marks, Mark::Chime).len(), 1, "one chime");
    assert_eq!(w.nodes[PARENT].max_level, 1);
}

#[test]
fn the_flag_is_stored_before_the_connected_state_and_the_chime_follows() {
    // spec: link-supervision/chime-on-connection
    // spec: link-supervision/connected-later
    let w = connected_pair();
    let order: Vec<&str> = w
        .order
        .iter()
        .map(String::as_str)
        .filter(|o| o.ends_with(":1") && !o.starts_with("pin"))
        .collect();
    assert_eq!(
        order,
        ["persisted:1", "connected:1", "chime:1"],
        "{:?}",
        w.order
    );
}

#[test]
fn a_connection_lost_after_connecting_escalates_to_level_3_without_the_chain() {
    // spec: link-supervision/mum-loses-the-connection-after-connecting
    let mut w = connected_pair();
    let mark = w.mark(PARENT);
    w.set_net(BABY, false);
    let marks = watch(&mut w, PARENT, 240_000);
    assert_eq!(
        chain_events(&w, PARENT, mark),
        0,
        "no chain after a connection"
    );
    assert_eq!(of(&marks, Mark::Lost).len(), 1);
    assert_eq!(w.nodes[PARENT].max_level, 3);
}

#[test]
fn the_levels_after_a_connection_come_at_20_60_and_180_seconds() {
    // spec: link-supervision/mum-loses-the-connection-after-connecting
    let mut w = connected_pair();
    w.advance(30_000);
    let t_down = w.now;
    w.set_net(BABY, false);
    let mut first = [None; 4];
    while w.now < 400_000_000 && first[3].is_none() {
        w.advance(250);
        let level = usize::from(w.status(PARENT).level);
        if first[level].is_none() {
            first[level] = Some(w.now);
        }
    }
    // Measured from the loss; the last contact is at most one heartbeat older.
    let slack = 5_500;
    for (level, after_s) in [(1, 20), (2, 60), (3, 180)] {
        let at = first[level].expect("level reached");
        let want = t_down + after_s * 1_000;
        assert!(
            (want - slack..=want + 1_000).contains(&at),
            "level {level} at {at}, expected {} to {}",
            want - slack,
            want + 1_000
        );
    }
}

#[test]
fn a_short_outage_recovers_without_level_2() {
    // spec: link-supervision/short-outage
    let mut w = connected_pair();
    w.set_net(BABY, false);
    w.advance(20_000);
    w.set_net(BABY, true);
    let marks = watch(&mut w, PARENT, 60_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert!(of(&marks, Mark::Lost).is_empty());
    assert!(w.nodes[PARENT].max_level < 2);
}

#[test]
fn a_long_outage_raises_level_2_and_is_restored_afterwards() {
    // The timing (`alarm_after_ms` + 2 s of `last_alive`) is asserted in `liveness.rs`, which
    // carries the marker.
    let mut w = connected_pair();
    w.set_net(BABY, false);
    watch(&mut w, PARENT, 90_000);
    assert!(w.nodes[PARENT].max_level >= 2);
    w.set_net(BABY, true);
    watch(&mut w, PARENT, 60_000);
    let restored = w.count_events(PARENT, 0, |e| matches!(e, LinkEvent::LinkRestored { .. }));
    assert_eq!(restored, 1);
}

#[test]
fn an_outage_of_45_s_either_recovers_or_raises_level_2() {
    // spec: link-supervision/grey-zone
    let mut w = connected_pair();
    w.set_net(BABY, false);
    w.advance(45_000);
    w.set_net(BABY, true);
    watch(&mut w, PARENT, 60_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    // The outage is shorter than the level 2 threshold: it stops at level 1.
    assert_eq!(w.nodes[PARENT].max_level, 1);
}

#[test]
fn a_return_after_a_loss_emits_one_more_chime() {
    // spec: link-supervision/chime-after-a-loss
    let mut w = connected_pair();
    let chimes = |w: &World| w.count_events(PARENT, 0, |e| matches!(e, LinkEvent::ConnectedChime));
    assert_eq!(chimes(&w), 1);
    w.set_net(BABY, false);
    w.advance(90_000);
    w.set_net(BABY, true);
    w.advance(60_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(chimes(&w), 2, "one chime per connection");
}

#[test]
fn a_resume_with_the_flag_set_escalates_fully() {
    // spec: link-supervision/mum-loses-the-connection-after-connecting
    let mut w = connected_pair();
    assert!(
        w.nodes[PARENT].cfg.connected_since_start,
        "the platform stored the flag"
    );
    w.set_net(BABY, false);
    w.restart(PARENT, 9);
    let mark = w.mark(PARENT);
    let marks = watch(&mut w, PARENT, 200_000);
    assert_eq!(chain_events(&w, PARENT, mark), 0, "{marks:?}");
    assert_eq!(w.nodes[PARENT].max_level, 3);
}

#[test]
fn a_resume_with_the_flag_unset_is_quiet_and_starts_a_new_chain() {
    // spec: link-supervision/baby-device-not-started
    let mut w = World::empty();
    let mut parent = cfg(Role::Parent, &PSK_A);
    parent.paired_before = true;
    parent.connected_since_start = false;
    w.add_node(cfg(Role::Baby, &PSK_A));
    w.add_node(parent);
    w.start(PARENT, 2);
    let t0 = w.now;
    let marks = watch(&mut w, PARENT, 121_000);
    assert_slots(
        &of(&marks, Mark::Soft),
        t0,
        &[15, 30, 45, 60, 75, 90, 105, 120],
        "soft tones",
    );
    assert_eq!(w.nodes[PARENT].max_level, 1);
}
