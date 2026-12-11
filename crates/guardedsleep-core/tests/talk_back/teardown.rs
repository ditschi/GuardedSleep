//! Teardown on every path that drops the live attempt, and interruptions on the parent.

use crate::common::*;
use crate::support::{
    attempt, data, last_peer_status, last_state, level, mic_calls, playback_calls, release, room,
    settings, start_talk, talk_world,
};
use guardedsleep_core::link::{LinkAction, LinkEvent, LinkInput};
use guardedsleep_core::protocol::TalkStatus;
use guardedsleep_core::talk::{TalkEndReason, TalkState};

/// A running talk, then `trigger`; the baby's playback closes before its attempt does, and the
/// parent's microphone closes with its attempt.
fn teardown_case(trigger: impl FnOnce(&mut World), parent_first: bool) {
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    level(&mut w, 1_000, 0.01, Some(0.3));
    let (baby_ix, parent_ix) = (
        w.nodes[BABY].talk_actions.len(),
        w.nodes[PARENT].talk_actions.len(),
    );
    trigger(&mut w);
    let baby: Vec<_> = w.nodes[BABY].talk_actions[baby_ix..]
        .iter()
        .map(|(_, a)| a.clone())
        .collect();
    let close = baby
        .iter()
        .position(|a| matches!(a, LinkAction::CloseAttempt { .. }))
        .expect("the baby's attempt closed");
    let stop = baby
        .iter()
        .position(|a| matches!(a, LinkAction::SetTalkPlayback { enabled: false, .. }))
        .expect("the baby's playback stopped");
    assert!(stop < close, "stop first: {baby:?}");
    let parent: Vec<_> = w.nodes[PARENT].talk_actions[parent_ix..]
        .iter()
        .map(|(_, a)| a.clone())
        .collect();
    assert!(
        parent
            .iter()
            .any(|a| matches!(a, LinkAction::SetTalkMic { enabled: false, .. })),
        "{parent:?}"
    );
    assert!(matches!(last_state(&w), Some(TalkState::Ended { .. })));
    let _ = parent_first;
}

#[test]
fn every_path_that_drops_the_live_attempt_stops_the_speaker_and_the_microphone() {
    // The data channel closes on the baby.
    teardown_case(
        |w| {
            let a = attempt(w, BABY);
            w.input(BABY, LinkInput::AttemptDataClosed { attempt: a });
        },
        false,
    );
    // The peer connection fails on the baby.
    teardown_case(
        |w| {
            let a = attempt(w, BABY);
            w.input(
                BABY,
                LinkInput::AttemptPcState {
                    attempt: a,
                    state: "failed".into(),
                },
            );
        },
        false,
    );
    // The parent stops on purpose: the baby gets the stop notice.
    teardown_case(|w| w.stop(PARENT), true);
    // The baby stops on purpose.
    teardown_case(|w| w.stop(BABY), false);
    // Liveness: the parent's network dies, nothing arrives for 25 s.
    teardown_case(
        |w| {
            w.set_net(PARENT, false);
            level(w, 40_000, 0.01, None);
        },
        false,
    );
}

#[test]
fn a_lost_link_ends_the_parent_side_with_link_lost_and_no_listen() {
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    let a = attempt(&w, PARENT);
    w.input(PARENT, LinkInput::AttemptDataClosed { attempt: a });
    assert_eq!(
        last_state(&w),
        Some(TalkState::Ended {
            reason: TalkEndReason::LinkLost
        })
    );
    assert_eq!(mic_calls(&w), vec![true, false]);
    assert!(
        !w.nodes[PARENT]
            .events
            .iter()
            .any(|e| matches!(e, LinkEvent::ListenChanged { enabled: true }))
    );
}

#[test]
fn a_stop_ends_the_talk_in_the_open_with_talk_end() {
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    w.stop(PARENT);
    assert_eq!(data(&w, PARENT, "talk_end").len(), 1);
    assert_eq!(
        last_state(&w),
        Some(TalkState::Ended {
            reason: TalkEndReason::Stopped
        })
    );
}

#[test]
fn an_alert_a_failed_microphone_and_a_switch_off_end_the_talk() {
    // An alert sound on the parent takes precedence: talk_end, microphone off, no listen.
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    w.input(PARENT, LinkInput::AlertPreemptsTalk);
    assert_eq!(
        last_state(&w),
        Some(TalkState::Ended {
            reason: TalkEndReason::Alert
        })
    );
    assert_eq!(data(&w, PARENT, "talk_end").len(), 1);
    assert_eq!(mic_calls(&w), vec![true, false]);
    assert!(
        !data(&w, PARENT, "listen")
            .iter()
            .any(|(_, m)| m["enabled"] == true)
    );
    // A permission revoked or a failed microphone ends it too, and the listen follows.
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    w.input(PARENT, LinkInput::TalkMicFailed);
    assert_eq!(
        last_state(&w),
        Some(TalkState::Ended {
            reason: TalkEndReason::MicFailed
        })
    );
    // Talk-back switched off on the baby during the talk: the playback stops at once.
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    level(&mut w, 2_000, 0.01, Some(0.3));
    settings(&mut w, false, true);
    let calls = playback_calls(&w);
    assert!(!calls.last().unwrap().1);
    assert_eq!(
        last_state(&w),
        Some(TalkState::Ended {
            reason: TalkEndReason::SwitchedOff
        })
    );
    assert_eq!(last_peer_status(&w).talk, Some(TalkStatus::Off));
}

#[test]
fn a_test_alert_is_unavailable_while_a_talk_runs() {
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    let m = w.mark(PARENT);
    let probes = |w: &World| {
        w.count_events(PARENT, m, |e| {
            matches!(e, LinkEvent::NoiseAlert { probe: true, .. })
        })
    };
    w.input(PARENT, LinkInput::RequestProbe);
    assert_eq!(probes(&w), 0);
    release(&mut w);
    w.input(PARENT, LinkInput::RequestProbe);
    assert_eq!(probes(&w), 1);
}

#[test]
fn a_parent_that_was_listening_keeps_listening_after_the_talk() {
    let mut w = talk_world();
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    start_talk(&mut w, 0.01);
    release(&mut w);
    let before = w.mark(PARENT);
    room(&mut w, 15_000, 0.01);
    assert_eq!(
        w.count_events(PARENT, before, |e| matches!(
            e,
            LinkEvent::ListenChanged { .. }
        )),
        0
    );
    assert_eq!(
        data(&w, PARENT, "listen").last().unwrap().1["enabled"],
        true
    );
    // Taking over the after-talk listen keeps it as well.
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    release(&mut w);
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    room(&mut w, 15_000, 0.01);
    assert_eq!(
        data(&w, PARENT, "listen").last().unwrap().1["enabled"],
        true
    );
}

// spec: talk-back/parent-was-listening
#[test]
fn the_baby_audio_is_ducked_while_the_button_is_held_and_plays_again_after_the_release() {
    let ducked = |w: &World| -> Option<bool> {
        w.nodes[PARENT]
            .talk_actions
            .iter()
            .rev()
            .find_map(|(_, a)| match a {
                LinkAction::SetPlaybackDucked { ducked, .. } => Some(*ducked),
                _ => None,
            })
    };
    let mut w = talk_world();
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    start_talk(&mut w, 0.01);
    assert_eq!(ducked(&w), Some(true), "silent while the button is held");
    release(&mut w);
    assert_eq!(ducked(&w), Some(false), "plays again after the release");
    room(&mut w, 15_000, 0.01);
    assert_eq!(
        data(&w, PARENT, "listen").last().unwrap().1["enabled"],
        true,
        "the listen the parent had stays on"
    );
}
