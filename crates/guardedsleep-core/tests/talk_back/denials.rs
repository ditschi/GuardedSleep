//! Every reason the baby denies a talk.

use crate::common::*;
use crate::support::{
    actions, baby_events, data, denied, last_peer_status, level, mic_calls, parent_states,
    playback_calls, press, raw, raw_capture_world, settings, start_talk, talk_world,
};
use guardedsleep_core::link::{LinkAction, LinkEvent, LinkInput, LinkState};
use guardedsleep_core::protocol::{DeviceStatus, TalkDenyReason, TalkStatus};
use guardedsleep_core::talk::TalkState;
use serde_json::json;

fn assert_denied(w: &World, reason: TalkDenyReason) {
    assert_eq!(denied(w), vec![Some(reason)]);
    assert!(
        w.nodes[BABY].talk_actions.is_empty(),
        "a denial plays nothing: {:?}",
        w.nodes[BABY].talk_actions
    );
    assert!(data(w, BABY, "talk_grant").is_empty());
    // A denial leaves the parent's microphone and ducking off again.
    assert_eq!(mic_calls(w), vec![false]);
    assert!(matches!(
        actions(w, PARENT).last(),
        Some(LinkAction::SetPlaybackDucked { ducked: false, .. })
    ));
}

#[test]
fn a_baby_with_talk_back_off_denies_and_says_off() {
    let mut w = talk_world();
    settings(&mut w, false, true);
    assert_eq!(last_peer_status(&w).talk, Some(TalkStatus::Off));
    press(&mut w);
    assert_denied(&w, TalkDenyReason::Off);
    assert_eq!(
        baby_events(&w, |e| matches!(e, LinkEvent::NoisePaused { .. })),
        0
    );
}

#[test]
fn a_parent_without_a_talk_line_is_unsupported() {
    let mut w = raw_capture_world();
    w.nodes[PARENT].parent_talk_direction = "inactive";
    w.connect_pair();
    // The attempt verified as usual.
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert_eq!(last_peer_status(&w).talk, Some(TalkStatus::Unsupported));
    press(&mut w);
    assert_denied(&w, TalkDenyReason::Unsupported);
}

#[test]
fn a_baby_that_cannot_play_sound_says_muted_and_denies() {
    // The user's own Do Not Disturb blocks alarm sounds.
    let mut w = talk_world();
    w.status_input(
        BABY,
        DeviceStatus {
            alarms_allowed: Some(false),
            ..Default::default()
        },
    );
    assert_eq!(last_peer_status(&w).talk, Some(TalkStatus::Muted));
    press(&mut w);
    assert_denied(&w, TalkDenyReason::Muted);

    // The platform could not set the volume.
    let mut w = talk_world();
    w.input(BABY, LinkInput::SetTalkMuted { muted: true });
    assert_eq!(last_peer_status(&w).talk, Some(TalkStatus::Muted));
    press(&mut w);
    assert_denied(&w, TalkDenyReason::Muted);
    w.input(BABY, LinkInput::SetTalkMuted { muted: false });
    assert_eq!(last_peer_status(&w).talk, Some(TalkStatus::On));
}

#[test]
fn a_second_request_while_a_talk_runs_is_busy_and_the_talk_continues() {
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    w.inject_data(BABY, &raw(json!({"type":"talk_request","v":3,"id":900})));
    let denies = data(&w, BABY, "talk_deny");
    // One second apart from the first request is needed for the rate limit to pass.
    assert_eq!(denies.len(), 1);
    assert_eq!(denies[0].1["reason"], "rate");
    level(&mut w, 1_000, 0.01, Some(0.3));
    w.inject_data(BABY, &raw(json!({"type":"talk_request","v":3,"id":901})));
    let denies = data(&w, BABY, "talk_deny");
    assert_eq!(denies.len(), 2);
    assert_eq!(
        (denies[1].1["id"].as_u64(), denies[1].1["reason"].as_str()),
        (Some(901), Some("busy"))
    );
    assert_eq!(playback_calls(&w).len(), 1, "A's talk goes on");
}

#[test]
fn requests_come_at_most_once_a_second_and_a_held_button_retries_a_rate_denial_once_silently() {
    let mut w = talk_world();
    // A request the baby accepts and the parent withdraws at once (id 100); a press 500 ms later
    // runs into the rate limit.
    w.inject_data(BABY, &raw(json!({"type":"talk_request","v":3,"id":100})));
    w.inject_data(BABY, &raw(json!({"type":"talk_end","v":3,"id":100})));
    assert!(data(&w, BABY, "talk_deny").is_empty());
    level(&mut w, 500, 0.01, None);
    press(&mut w);
    assert_eq!(data(&w, BABY, "talk_deny")[0].1["reason"], "rate");
    // The parent keeps showing "one moment" and asks again after a second.
    assert_eq!(parent_states(&w), vec![TalkState::Requesting]);
    assert_eq!(data(&w, PARENT, "talk_request").len(), 1);
    level(&mut w, 1_000, 0.01, None);
    assert_eq!(data(&w, PARENT, "talk_request").len(), 2);
    // The second answer is the cooldown that follows the withdrawn talk: no retry loop.
    assert!(matches!(
        denied(&w).as_slice(),
        [Some(TalkDenyReason::Cooldown { .. })]
    ));
    level(&mut w, 3_000, 0.01, None);
    assert_eq!(data(&w, PARENT, "talk_request").len(), 2);
}
