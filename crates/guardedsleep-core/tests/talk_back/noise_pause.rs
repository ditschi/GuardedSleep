//! The noise pause during a talk.

use crate::common::*;
use crate::support::{
    HOLD_MS, baby_events, chime_done, data, level, press, raw, release, room, start_talk,
    talk_world,
};
use guardedsleep_core::link::{LinkEvent, LinkInput};
use serde_json::json;

fn heartbeat_rms(w: &World, from: u64, to: u64) -> Vec<bool> {
    data(w, BABY, "heartbeat")
        .iter()
        .filter(|(t, _)| *t >= from && *t < to)
        .map(|(_, m)| m.get("rms").is_some())
        .collect()
}

#[test]
fn a_loud_talk_in_a_quiet_room_raises_no_alert_and_hides_the_level_from_the_parent() {
    let mut w = talk_world();
    let alerts = noise_alerts(&w);
    let talk_from = w.now;
    start_talk(&mut w, 0.01);
    // The baby's own speaker at a high level for 20 s: nothing reaches the gate.
    level(&mut w, 20_000, 0.6, Some(0.5));
    assert!(
        w.nodes[BABY].mic_calls.is_empty(),
        "no audio for noise during the talk"
    );
    release(&mut w);
    // The pause ends 2 s after the playback. The window rule reaches the 0.3 s hold with three
    // loud samples, one earlier than the old rule, so the tail is 100 ms shorter than before (2_500 fails, 2_400 passes).
    level(&mut w, 2_400, 0.6, Some(0.5));
    let talk_to = w.now;
    // Afterwards the room is quiet again.
    room(&mut w, 65_000, 0.01);
    assert_eq!(
        noise_alerts(&w),
        alerts,
        "no noise alert, during or after the talk"
    );
    // Audio flows afterwards only for the parent's 60 s listen, not for noise.
    assert_eq!(w.nodes[BABY].mic_calls, vec![true, false]);
    // The baby's heartbeats carry no level during the pause and do afterwards.
    let during = heartbeat_rms(&w, talk_from, talk_to);
    assert!(
        !during.is_empty() && during.iter().all(|has| !has),
        "{during:?}"
    );
    let after = heartbeat_rms(&w, talk_to + 1_000, w.now);
    assert!(
        !after.is_empty() && after.iter().all(|has| *has),
        "{after:?}"
    );
    assert_eq!(
        baby_events(&w, |e| matches!(e, LinkEvent::NoisePaused { paused: true })),
        1
    );
    assert_eq!(
        baby_events(&w, |e| matches!(
            e,
            LinkEvent::NoisePaused { paused: false }
        )),
        1
    );
    // The parent saw the pause, and the note went away after the tail.
    let seen: Vec<bool> = w.nodes[PARENT]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::NoisePaused { paused } => Some(*paused),
            _ => None,
        })
        .collect();
    assert_eq!(seen, vec![true, false]);
}

#[test]
fn a_cry_that_starts_during_a_talk_is_reported_within_the_limit_plus_tail_plus_hold() {
    let mut w = talk_world();
    let granted = start_talk(&mut w, 0.01);
    level(&mut w, 5_000, 0.01, Some(0.3));
    let cry_at = w.now;
    // The child cries and keeps crying; the parent holds until the baby cuts the talk.
    let alerts = noise_alerts(&w);
    while noise_alerts(&w) == alerts && w.now < cry_at + 60_000 {
        level(&mut w, 100, 0.6, Some(0.3));
    }
    let alert_at = w.now;
    assert!(noise_alerts(&w) > alerts, "the cry is reported");
    assert!(alert_at > granted + 30_000, "not during the talk");
    assert!(
        alert_at <= granted + 30_000 + 2_000 + HOLD_MS + 300,
        "{} ms after the cry started",
        alert_at - cry_at
    );
    // The paused talk was shown to the parent until then.
    assert!(
        w.nodes[PARENT]
            .events
            .iter()
            .any(|e| matches!(e, LinkEvent::NoisePaused { paused: true }))
    );
}

#[test]
fn a_noise_event_that_is_running_continues_through_a_talk_without_a_new_alert() {
    let mut w = talk_world();
    // The baby cries: one alert, microphone open.
    level(&mut w, 1_000, 0.6, None);
    assert_eq!(noise_alerts(&w), 1);
    assert_eq!(w.nodes[BABY].mic_calls, vec![true]);
    // The parent talks while the child still cries (a talk press is an acknowledgment).
    press(&mut w);
    level(&mut w, 600, 0.6, None);
    chime_done(&mut w);
    w.input(PARENT, LinkInput::TalkMicAttached);
    level(&mut w, 10_000, 0.6, Some(0.3));
    release(&mut w);
    level(&mut w, 3_000, 0.6, Some(0.3));
    assert_eq!(noise_alerts(&w), 1, "no new alert");
    assert_eq!(
        w.nodes[BABY].mic_calls,
        vec![true],
        "audio to the parents keeps flowing as before"
    );
    // Afterwards the gate is still loud and ends the event the usual way once the parent's
    // after-talk listen is over as well.
    room(&mut w, 65_000, 0.01);
    assert_eq!(w.nodes[BABY].mic_calls, vec![true, false]);
}

fn heartbeat(rms: f64) -> String {
    raw(json!({"type":"heartbeat","v":3,"t":1,"seq":1,"rms":rms}))
}

/// A heartbeat in a breath: a level far below the threshold, the gate loud.
fn heartbeat_gate_loud() -> String {
    raw(json!({"type":"heartbeat","v":3,"t":1,"seq":1,"rms":0.01,"loud":true}))
}

/// The parent has a paused noise event; loud heartbeats arrive while the baby says whether its
/// noise detection is paused. Returns the alerts started after the pause ended.
fn alerts_after_pause(baby_paused: bool, beat: fn() -> String) -> usize {
    let mut w = talk_world();
    level(&mut w, 1_000, 0.6, None);
    assert_eq!(noise_alerts(&w), 1);
    room(&mut w, 200, 0.01);
    w.input(
        PARENT,
        LinkInput::StartPause {
            duration_ms: 60_000,
            undo_extended: false,
        },
    );
    if baby_paused {
        w.inject_data(
            PARENT,
            &raw(json!({"type":"device_status","v":3,"noise_paused":true,"talk":"on","talker":"other"})),
        );
    }
    // Loud heartbeats at 20, 39 and 58 s; the pause ends at 61 s.
    for _ in 0..3 {
        room(&mut w, 19_000, 0.01);
        w.inject_data(PARENT, &beat());
    }
    let mark = w.mark(PARENT);
    room(&mut w, 20_000, 0.01);
    w.count_events(PARENT, mark, |e| {
        matches!(e, LinkEvent::NoiseAlertStarted { .. })
    })
}

#[test]
fn levels_from_the_pause_do_not_extend_a_noise_event_on_the_parent() {
    // Control: loud heartbeats of a baby that is not paused keep the event alive; when the pause
    // ends it restarts with an alert.
    assert_eq!(alerts_after_pause(false, || heartbeat(0.9)), 1);
    // While the baby says that its detection is paused, the same heartbeats are ignored: the event
    // is long over when the pause ends.
    assert_eq!(alerts_after_pause(true, || heartbeat(0.9)), 0);
}

#[test]
fn a_loud_gate_in_a_heartbeat_follows_the_same_talk_pause_rule() {
    // Control: a loud gate keeps the event alive like a loud level.
    assert_eq!(alerts_after_pause(false, heartbeat_gate_loud), 1);
    // The pause ends during a talk: the parent's own voice must not raise an alert through it.
    assert_eq!(alerts_after_pause(true, heartbeat_gate_loud), 0);
}

#[test]
fn a_talk_press_acknowledges_the_running_noise_event() {
    let reacted = |press_talk: bool| {
        let mut w = talk_world();
        level(&mut w, 1_000, 0.6, None);
        level(&mut w, 2_000, 0.6, None);
        if press_talk {
            press(&mut w);
            release(&mut w);
        }
        level(&mut w, 150_000, 0.01, None);
        w.nodes[PARENT].events.iter().find_map(|e| match e {
            LinkEvent::NoiseEnded { reacted, .. } => Some(*reacted),
            _ => None,
        })
    };
    assert_eq!(reacted(false), Some(false));
    assert_eq!(reacted(true), Some(true));
}

#[test]
fn the_pause_leaves_mic_silent_alone() {
    let mut w = talk_world();
    let mic_status = |w: &World| {
        w.nodes[PARENT].events.iter().filter(|e| matches!(e, LinkEvent::PeerStatus { status } if status.mic_silent == Some(true))).count()
    };
    start_talk(&mut w, 0.01);
    // Digital silence for longer than the 30 s the mic check needs, all inside the pause.
    level(&mut w, 29_000, 0.0, Some(0.3));
    release(&mut w);
    level(&mut w, 2_800, 0.0, Some(0.3));
    assert_eq!(mic_status(&w), 0);
    // After the pause the count starts over: 30 s of silence later it reports.
    room(&mut w, 25_000, 0.0);
    assert_eq!(mic_status(&w), 0);
    room(&mut w, 8_000, 0.0);
    assert_eq!(mic_status(&w), 1);
}

#[test]
fn a_talks_noise_pause_does_not_restart_the_audio_tail() {
    // spec: audio-monitoring/talk-s-noise-pause-does-not-restart-the-tail
    let mut w = talk_world();
    room(&mut w, 3_000, 0.5);
    assert_eq!(w.nodes[BABY].mic_calls.last(), Some(&true));
    room(&mut w, 3_000, 0.01);
    assert_eq!(
        w.nodes[BABY].mic_calls.last(),
        Some(&true),
        "the gate is quiet, the tail runs"
    );
    start_talk(&mut w, 0.01);
    // Loud levels of the baby's own speaker for 20 s: they do not reach the tail.
    level(&mut w, 20_000, 0.6, Some(0.5));
    assert_eq!(
        w.nodes[BABY].mic_calls.last(),
        Some(&false),
        "the tail ended during the talk"
    );
}
