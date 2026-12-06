//! Grant and release of a held talk, and the talk level.

use crate::common::*;
use crate::support::{
    actions, attempt, baby_events, chime_done, data, last_peer_status, last_state, level,
    mic_calls, parent_states, playback_calls, press, raw, raw_capture_world, release, room,
    talk_world,
};
use guardedsleep_core::link::{LinkAction, LinkEvent, LinkInput};
use guardedsleep_core::protocol::{TalkStatus, Talker};
use guardedsleep_core::talk::{TalkEndReason, TalkLevel, TalkState};
use serde_json::json;

#[test]
fn the_talk_level_is_a_baby_setting_no_parent_message_changes() {
    let mut w = talk_world();
    // A platform value off the grid lands on the nearest step.
    w.input(
        BABY,
        LinkInput::SetTalkBack {
            enabled: true,
            level: TalkLevel { pct: 33 },
            chime: true,
        },
    );
    // A request that smuggles a level and a volume in: unknown fields are ignored.
    w.inject_data(
        BABY,
        &raw(json!({"type":"talk_request","v":3,"id":1,"level":70,"volume":100})),
    );
    let chime_levels: Vec<u8> = actions(&w, BABY)
        .iter()
        .filter_map(|a| match a {
            LinkAction::PlayTalkChime { level, .. } => Some(level.pct),
            _ => None,
        })
        .collect();
    assert_eq!(chime_levels, vec![30]);
    chime_done(&mut w);
    let playback: Vec<u8> = actions(&w, BABY)
        .iter()
        .filter_map(|a| match a {
            LinkAction::SetTalkPlayback {
                enabled: true,
                level,
                ..
            } => Some(level.pct),
            _ => None,
        })
        .collect();
    assert_eq!(playback, vec![30]);
}

/// Before any talk: no talk action on either side, and the baby reports talk-back as on.
fn assert_idle_before_the_talk(w: &World) {
    assert!(w.nodes[BABY].talk_actions.is_empty());
    let status = last_peer_status(w);
    assert_eq!(status.talk, Some(TalkStatus::On));
    assert_eq!(status.talker, Some(Talker::None));
    assert_eq!(status.noise_paused, None);
}

/// The press ducks the baby's audio on the parent and the baby plays the chime; nothing plays and
/// no grant goes out yet.
fn assert_requested_and_chiming(w: &World) {
    assert_eq!(last_state(w), Some(TalkState::Requesting));
    assert!(matches!(
        actions(w, PARENT).as_slice(),
        [LinkAction::SetPlaybackDucked { ducked: true, .. }]
    ));
    assert!(matches!(
        actions(w, BABY).as_slice(),
        [LinkAction::PlayTalkChime { level, .. }] if level.pct == 50
    ));
    assert_eq!(
        data(w, PARENT, "talk_request").len(),
        1,
        "one request, with the parent's id"
    );
    assert!(playback_calls(w).is_empty());
    assert!(data(w, BABY, "talk_grant").is_empty());
}

/// The chime ended: the baby's playback is a 30 s lease and the grant carries the request's id.
fn assert_granted_at(w: &World, granted_at: u64) {
    assert_eq!(
        playback_calls(w),
        vec![(granted_at, true, granted_at + 30_000)],
        "a lease"
    );
    let Some(LinkAction::SetTalkPlayback {
        level: lvl,
        fade_in_ms,
        attempt: a,
        ..
    }) = actions(w, BABY).pop()
    else {
        panic!("playback action");
    };
    assert_eq!(
        (lvl, fade_in_ms, a),
        (TalkLevel::new(50), 800, attempt(w, BABY))
    );
    let grants = data(w, BABY, "talk_grant");
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].1["max_ms"], 30_000);
    assert_eq!(
        grants[0].1["id"],
        data(w, PARENT, "talk_request")[0].1["id"]
    );
    assert_eq!(
        mic_calls(w),
        vec![true],
        "the grant opens the parent's microphone"
    );
}

/// "Speak now" only once the microphone is attached; then both sides show the talk.
fn assert_speaking_after_the_mic_attached(w: &mut World, granted_at: u64) {
    assert_eq!(last_state(w), Some(TalkState::Requesting));
    w.input(PARENT, LinkInput::TalkMicAttached);
    assert_eq!(
        last_state(w),
        Some(TalkState::Talking {
            until_ms: granted_at + 30_000
        })
    );
    assert_eq!(
        baby_events(w, |e| matches!(
            e,
            LinkEvent::TalkActive { active: true, .. }
        )),
        1
    );
    let status = last_peer_status(w);
    assert_eq!(status.talker, Some(Talker::You));
    assert_eq!(status.noise_paused, Some(true));
}

/// Release: talk_end, the microphone closes, the baby's audio resumes, a 10 s listen starts.
fn assert_release_ends_the_talk(w: &World) {
    assert_eq!(
        last_state(w),
        Some(TalkState::Ended {
            reason: TalkEndReason::Released
        })
    );
    assert_eq!(data(w, PARENT, "talk_end").len(), 1);
    assert_eq!(mic_calls(w), vec![true, false]);
    assert!(matches!(
        actions(w, PARENT).last(),
        Some(LinkAction::SetPlaybackDucked { ducked: false, .. })
    ));
    assert_eq!(data(w, PARENT, "listen").last().unwrap().1["enabled"], true);
}

/// The baby plays for the drain, then closes the lease.
fn assert_drain_then_lease_closes(w: &mut World, released_at: u64) {
    level(w, 200, 0.01, Some(0.3));
    assert_eq!(playback_calls(w).len(), 1, "still draining");
    level(w, 200, 0.01, Some(0.3));
    let calls = playback_calls(w);
    assert_eq!(calls.len(), 2);
    assert!(!calls[1].1 && calls[1].0 >= released_at + 300);
    assert_eq!(
        baby_events(w, |e| matches!(
            e,
            LinkEvent::TalkActive {
                active: false,
                duration_ms
            } if *duration_ms >= 5_000
        )),
        1
    );
}

/// The listen ends 10 s after the release.
fn assert_listen_ends_ten_seconds_after_the_release(w: &mut World) {
    let before = w.mark(PARENT);
    let listen_off = |e: &LinkEvent| matches!(e, LinkEvent::ListenChanged { enabled: false });
    room(w, 9_000, 0.01);
    assert_eq!(w.count_events(PARENT, before, listen_off), 0);
    room(w, 2_000, 0.01);
    assert_eq!(w.count_events(PARENT, before, listen_off), 1);
    assert_eq!(
        data(w, PARENT, "listen").last().unwrap().1["enabled"],
        false
    );
}

#[test]
fn a_held_talk_runs_from_the_chime_to_the_release_and_the_baby_stays_silent_otherwise() {
    let mut w = talk_world();
    assert_idle_before_the_talk(&w);

    press(&mut w);
    assert_requested_and_chiming(&w);

    level(&mut w, 600, 0.01, None);
    chime_done(&mut w);
    let granted_at = w.now;
    assert_granted_at(&w, granted_at);
    assert_speaking_after_the_mic_attached(&mut w, granted_at);

    level(&mut w, 5_000, 0.01, Some(0.3));
    let released_at = w.now;
    release(&mut w);
    assert_release_ends_the_talk(&w);
    assert_drain_then_lease_closes(&mut w, released_at);
    assert_listen_ends_ten_seconds_after_the_release(&mut w);
}

#[test]
fn a_verified_attempt_before_the_pin_gets_no_talk() {
    // spec: talk-back/no-answer-from-the-baby-unit-failure
    let mut w = raw_capture_world();
    w.nodes[PARENT].drop_parent_pin = true;
    w.connect_pair();
    room(&mut w, 3_000, 0.01);
    press(&mut w);
    // Within the 3 s window the request stays open: no early give-up.
    room(&mut w, 2_900, 0.01);
    assert_eq!(parent_states(&w), vec![TalkState::Requesting]);
    room(&mut w, 1_100, 0.01);
    // The baby ignores the request: no chime, no grant, no denial, nothing plays.
    assert!(w.nodes[BABY].talk_actions.is_empty());
    assert!(data(&w, BABY, "talk_grant").is_empty() && data(&w, BABY, "talk_deny").is_empty());
    // The parent gives up after 3 s with "no answer" and tells the baby to stop.
    assert_eq!(
        parent_states(&w),
        vec![
            TalkState::Requesting,
            TalkState::Ended {
                reason: TalkEndReason::NoAnswer
            }
        ]
    );
    assert_eq!(data(&w, PARENT, "talk_end").len(), 1);
    assert_eq!(mic_calls(&w), vec![false]);
}

#[test]
fn a_press_without_a_link_sends_nothing() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(PARENT, 2);
    press(&mut w);
    assert!(w.nodes[PARENT].talk_actions.is_empty());
    assert!(parent_states(&w).is_empty());
    w.input(PARENT, LinkInput::SetTalk { pressed: false });
    assert!(parent_states(&w).is_empty());
}
