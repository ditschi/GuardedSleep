//! Stale ids and settings that cannot be changed from afar.

use crate::common::*;
use crate::support::{
    attempt, baby_events, chime_done, data, last_peer_status, level, mic_calls, parent_states,
    playback_calls, press, raw, release, settings, start_talk, talk_world,
};
use guardedsleep_core::link::LinkInput;
use guardedsleep_core::protocol::TalkStatus;
use guardedsleep_core::talk::TalkState;
use serde_json::json;

#[test]
fn stale_ids_never_have_an_effect() {
    let mut w = talk_world();
    press(&mut w);
    let id = data(&w, PARENT, "talk_request")[0].1["id"]
        .as_u64()
        .unwrap();
    // The baby's answers for another id do nothing to the parent.
    w.inject_data(
        PARENT,
        &raw(json!({"type":"talk_grant","v":3,"id":id + 7,"max_ms":30000})),
    );
    w.inject_data(
        PARENT,
        &raw(json!({"type":"talk_deny","v":3,"id":id + 7,"reason":"off"})),
    );
    w.inject_data(PARENT, &raw(json!({"type":"talk_end","v":3,"id":id + 7})));
    assert!(mic_calls(&w).is_empty());
    assert_eq!(parent_states(&w), vec![TalkState::Requesting]);
    // A request, then an end for another id: the baby's talk runs on.
    chime_done(&mut w);
    w.inject_data(BABY, &raw(json!({"type":"talk_end","v":3,"id":id + 7})));
    level(&mut w, 1_000, 0.01, Some(0.3));
    assert_eq!(playback_calls(&w).len(), 1);
    // After the talk ended, its old messages are stale too.
    release(&mut w);
    level(&mut w, 1_000, 0.01, None);
    let mics = mic_calls(&w);
    w.inject_data(
        PARENT,
        &raw(json!({"type":"talk_grant","v":3,"id":id,"max_ms":30000})),
    );
    assert_eq!(mic_calls(&w), mics);
}

#[test]
fn nothing_on_the_wire_changes_the_baby_talk_back_settings() {
    let mut w = talk_world();
    settings(&mut w, false, false);
    for msg in [
        json!({"type":"set_talk_back","v":3,"enabled":true,"level":"high","chime":true}),
        json!({"type":"talk_request","v":3,"id":55,"enabled":true,"level":"high"}),
    ] {
        w.inject_data(BABY, &raw(msg));
    }
    // The request is only a request: denied as off, nothing plays.
    assert_eq!(data(&w, BABY, "talk_deny")[0].1["reason"], "off");
    assert!(w.nodes[BABY].talk_actions.is_empty());
    assert_eq!(last_peer_status(&w).talk, Some(TalkStatus::Off));
}

#[test]
fn settings_are_accepted_before_start_and_survive_a_restart() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    settings(&mut w, false, true);
    w.connect_pair();
    assert_eq!(last_peer_status(&w).talk, Some(TalkStatus::Off));
    w.stop(BABY);
    w.start(BABY, 9);
    w.advance(8_000);
    assert_eq!(last_peer_status(&w).talk, Some(TalkStatus::Off));
}

#[test]
fn talk_audio_outside_a_grant_warns_once_per_attempt_and_never_during_a_talk() {
    let mut w = talk_world();
    let a = attempt(&w, BABY);
    w.input(BABY, LinkInput::TalkRtpOutsideGrant { attempt: a });
    w.input(BABY, LinkInput::TalkRtpOutsideGrant { attempt: a });
    let warnings = |w: &World| baby_events(w, security_warning("talk_audio_outside_grant"));
    assert_eq!(warnings(&w), 1);
    // Another attempt number is nobody's.
    w.input(BABY, LinkInput::TalkRtpOutsideGrant { attempt: a + 50 });
    assert_eq!(warnings(&w), 1);
    let mut w = talk_world();
    start_talk(&mut w, 0.01);
    let a = attempt(&w, BABY);
    w.input(BABY, LinkInput::TalkRtpOutsideGrant { attempt: a });
    assert_eq!(warnings(&w), 0);
}
