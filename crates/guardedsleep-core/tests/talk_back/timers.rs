//! The deadline, the answer timeout and a release before the grant.

use crate::common::*;
use crate::support::{
    actions, baby_events, chime_done, data, last_peer_status, last_state, level, mic_calls,
    playback_calls, press, release, settings, start_talk, talk_world,
};
use guardedsleep_core::link::{LinkAction, LinkEvent};
use guardedsleep_core::talk::{TalkEndReason, TalkState};

#[test]
fn the_baby_ends_a_talk_30_seconds_after_the_grant_whatever_the_parent_does() {
    // spec: talk-back/screen-reader-talk-reaches-the-cap
    let mut w = talk_world();
    let granted = start_talk(&mut w, 0.01);
    // The parent never lets go; 29.7 s later the speaker is still on, then it is not.
    level(&mut w, 29_700, 0.01, Some(0.3));
    assert_eq!(playback_calls(&w).len(), 1);
    level(&mut w, 600, 0.01, Some(0.3));
    let calls = playback_calls(&w);
    assert_eq!(calls.len(), 2);
    assert!(!calls[1].1);
    assert!(calls[1].0 >= granted + 30_000 && calls[1].0 <= granted + 30_500);
    // The baby tells the parent, who ends with the limit; the microphone closes.
    assert_eq!(data(&w, BABY, "talk_end").len(), 1);
    assert_eq!(
        last_state(&w),
        Some(TalkState::Ended {
            reason: TalkEndReason::Limit
        })
    );
    assert_eq!(mic_calls(&w), vec![true, false]);
}

#[test]
fn a_parent_that_releases_before_the_grant_never_sends_audio_and_the_chime_stops() {
    // spec: talk-back/released-before-the-grant
    let mut w = talk_world();
    press(&mut w);
    level(&mut w, 200, 0.01, None);
    release(&mut w);
    // The baby cancels the chime and never grants.
    let calls = playback_calls(&w);
    assert_eq!(calls.len(), 1);
    assert!(!calls[0].1);
    assert!(data(&w, BABY, "talk_grant").is_empty());
    assert_eq!(
        baby_events(&w, |e| matches!(e, LinkEvent::TalkActive { .. })),
        0
    );
    // The parent's microphone was only ever told to close.
    assert_eq!(mic_calls(&w), vec![false]);
    // A late chime report starts nothing.
    chime_done(&mut w);
    assert_eq!(playback_calls(&w).len(), 1);
    assert!(data(&w, BABY, "talk_grant").is_empty());
    // The talk is a short pause like any other, with its tail and cooldown.
    level(&mut w, 1_000, 0.01, None);
    assert_eq!(last_peer_status(&w).noise_paused, Some(true));
    level(&mut w, 2_000, 0.01, None);
    assert_eq!(last_peer_status(&w).noise_paused, None);
    assert!(last_peer_status(&w).talk_retry_in_ms.is_some());
}

#[test]
fn the_chime_that_never_reports_its_end_is_cut_after_1500_ms() {
    let mut w = talk_world();
    press(&mut w);
    level(&mut w, 1_400, 0.01, None);
    assert!(data(&w, BABY, "talk_grant").is_empty());
    level(&mut w, 200, 0.01, None);
    assert_eq!(data(&w, BABY, "talk_grant").len(), 1);
}

#[test]
fn without_a_chime_the_voice_starts_at_once() {
    let mut w = talk_world();
    settings(&mut w, true, false);
    press(&mut w);
    assert!(
        !actions(&w, BABY)
            .iter()
            .any(|a| matches!(a, LinkAction::PlayTalkChime { .. }))
    );
    assert_eq!(data(&w, BABY, "talk_grant").len(), 1);
}
