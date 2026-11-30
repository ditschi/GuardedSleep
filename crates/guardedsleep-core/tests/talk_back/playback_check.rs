//! The playback check: was the talk heard in the baby's room.

use crate::common::*;
use crate::support::{
    chime_done, data, denied, last_peer_status, level, press, raw_capture_pair, release, room,
    settings, talk_world,
};
use guardedsleep_core::link::{LinkEvent, LinkInput};
use guardedsleep_core::protocol::{PlaybackResult, TalkAudible};

/// One complete talk of 5 s with the room at `room_rms` during the chime and `voice_room` during
/// the voice, then enough quiet for the cooldown. Returns the result the parent got, if any.
fn checked_talk(
    w: &mut World,
    chime_room: f64,
    voice_room: f64,
    voice: f64,
) -> Option<PlaybackResult> {
    let mark = w.mark(PARENT);
    press(w);
    level(w, 600, chime_room, None);
    chime_done(w);
    w.input(PARENT, LinkInput::TalkMicAttached);
    level(w, 5_000, voice_room, Some(voice));
    release(w);
    room(w, 14_000, 0.01);
    w.events_since(PARENT, mark).iter().find_map(|e| match e {
        LinkEvent::TalkPlayback { result } => Some(*result),
        _ => None,
    })
}

#[test]
fn a_talk_that_the_baby_microphone_hears_is_heard() {
    let mut w = talk_world();
    assert_eq!(
        checked_talk(&mut w, 0.05, 0.01, 0.3),
        Some(PlaybackResult::Heard)
    );
    // The voice alone, with the chime off, is enough as well.
    settings(&mut w, true, false);
    assert_eq!(
        checked_talk(&mut w, 0.01, 0.05, 0.3),
        Some(PlaybackResult::Heard)
    );
}

#[test]
fn a_talk_that_the_room_does_not_show_is_unconfirmed() {
    let mut w = talk_world();
    assert_eq!(
        checked_talk(&mut w, 0.011, 0.011, 0.3),
        Some(PlaybackResult::Unconfirmed)
    );
}

#[test]
fn a_silent_parent_without_a_chime_is_not_judged() {
    let mut w = talk_world();
    settings(&mut w, true, false);
    assert_eq!(
        checked_talk(&mut w, 0.011, 0.011, 0.001),
        Some(PlaybackResult::Unknown)
    );
}

#[test]
fn the_check_says_unknown_without_raw_capture() {
    let mut w = talk_world();
    w.input(BABY, LinkInput::SetRawCapture { raw: false });
    assert_eq!(
        checked_talk(&mut w, 0.05, 0.05, 0.3),
        Some(PlaybackResult::Unknown)
    );
}

/// 3 s of a room whose level jumps between 0.3 and 0.9 every 100 ms.
fn jumpy_room(w: &mut World) {
    for i in 0..30 {
        w.advance_by(100, 100);
        w.input(
            BABY,
            LinkInput::AudioLevel {
                rms: if i % 2 == 0 { 0.3 } else { 0.9 },
            },
        );
    }
}

#[test]
fn a_white_noise_machine_and_a_crying_child_keep_the_check_at_unknown() {
    // A steady level at the noise threshold.
    let mut w = raw_capture_pair();
    room(&mut w, 3_000, 0.2);
    assert_eq!(
        checked_talk(&mut w, 0.5, 0.5, 0.3),
        Some(PlaybackResult::Unknown)
    );
    // A crying child: the baseline is unstable and a noise event runs.
    let mut w = raw_capture_pair();
    jumpy_room(&mut w);
    assert_eq!(
        checked_talk(&mut w, 0.95, 0.95, 0.3),
        Some(PlaybackResult::Unknown)
    );
}

#[test]
fn three_unconfirmed_talks_warn_but_never_deny_and_a_heard_one_clears_the_warning() {
    let mut w = talk_world();
    for n in 1..=3 {
        assert_eq!(
            checked_talk(&mut w, 0.011, 0.011, 0.3),
            Some(PlaybackResult::Unconfirmed)
        );
        let audible = last_peer_status(&w).talk_audible;
        assert_eq!(
            audible,
            (n == 3).then_some(TalkAudible::Uncertain),
            "after talk {n}"
        );
    }
    // The warning does not deny a request: the next talk is granted.
    let grants = data(&w, BABY, "talk_grant").len();
    assert_eq!(
        checked_talk(&mut w, 0.05, 0.01, 0.3),
        Some(PlaybackResult::Heard)
    );
    assert_eq!(data(&w, BABY, "talk_grant").len(), grants + 1);
    assert!(denied(&w).is_empty());
    assert_eq!(last_peer_status(&w).talk_audible, None);
    // Unknown results count for nothing in either direction; an adult at the settings clears it.
    let mut w = talk_world();
    for _ in 0..3 {
        checked_talk(&mut w, 0.011, 0.011, 0.3);
    }
    assert_eq!(
        last_peer_status(&w).talk_audible,
        Some(TalkAudible::Uncertain)
    );
    w.input(BABY, LinkInput::TalkSettingsOpened);
    assert_eq!(last_peer_status(&w).talk_audible, None);
}

#[test]
fn a_crying_child_who_is_talked_to_three_times_gets_no_warning() {
    let mut w = raw_capture_pair();
    for _ in 0..3 {
        // Loud, jumpy room before and during every talk.
        jumpy_room(&mut w);
        assert_eq!(
            checked_talk(&mut w, 0.5, 0.5, 0.3),
            Some(PlaybackResult::Unknown)
        );
        assert!(denied(&w).is_empty());
    }
    assert_eq!(last_peer_status(&w).talk_audible, None);
}
