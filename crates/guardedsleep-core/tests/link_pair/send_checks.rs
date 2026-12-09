//! The baby's self-checks of its audio sender: a leak while muted and a resume that delivers
//! nothing (`quiet-link-no-rtp`, group 1).

use crate::common::*;
use guardedsleep_core::link::{LinkAction, LinkEvent, LinkInput};

fn leak_notices(w: &World) -> Vec<(u32, u32)> {
    w.nodes[BABY]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::QuietSendLeak { kbps, mb_per_night } => Some((*kbps, *mb_per_night)),
            _ => None,
        })
        .collect()
}

fn retries(w: &World) -> usize {
    w.nodes[BABY]
        .talk_actions
        .iter()
        .filter(|(_, a)| matches!(a, LinkAction::RetryAudioAttach))
        .count()
}

fn parent_status(w: &World) -> Option<guardedsleep_core::protocol::DeviceStatus> {
    w.nodes[PARENT].events.iter().rev().find_map(|e| match e {
        LinkEvent::PeerStatus { status } => Some(status.clone()),
        _ => None,
    })
}

// spec: audio-monitoring/browser-that-keeps-sending
#[test]
fn a_send_leak_gives_the_baby_one_notice_with_the_night_estimate_and_reaches_the_parent() {
    let mut w = World::connected();
    w.input(BABY, LinkInput::QuietSendLeak { kbps: 12 });
    w.advance(2_000);
    // 12 kbit/s over 10 h is 54 MB.
    assert_eq!(leak_notices(&w), vec![(12, 54)]);
    assert_eq!(parent_status(&w).and_then(|s| s.send_leak_kbps), Some(12));
    // The same leak measured again does not repeat the notice.
    w.input(BABY, LinkInput::QuietSendLeak { kbps: 13 });
    assert_eq!(leak_notices(&w).len(), 1);
    // A clean check re-arms it and clears the parent's value.
    w.input(BABY, LinkInput::QuietSendLeak { kbps: 0 });
    w.advance(2_000);
    assert_eq!(parent_status(&w).and_then(|s| s.send_leak_kbps), None);
    w.input(BABY, LinkInput::QuietSendLeak { kbps: 8 });
    assert_eq!(leak_notices(&w), vec![(12, 54), (8, 36)]);
}

// spec: audio-monitoring/audio-does-not-resume
#[test]
fn a_resume_that_fails_twice_tells_the_parent_that_no_sound_arrives() {
    let mut w = World::connected();
    w.input(BABY, LinkInput::AudioResumeFailed);
    w.advance(2_000);
    assert_eq!(retries(&w), 1, "the first failure asks for one more attach");
    assert_eq!(parent_status(&w).and_then(|s| s.no_sound), None);
    w.input(BABY, LinkInput::AudioResumeFailed);
    w.advance(2_000);
    assert_eq!(retries(&w), 1, "no third attach");
    assert_eq!(parent_status(&w).and_then(|s| s.no_sound), Some(true));
}

// spec: audio-monitoring/audio-does-not-resume
#[test]
fn noise_events_still_reach_the_parent_while_no_sound_arrives() {
    let mut w = World::connected();
    w.input(BABY, LinkInput::AudioResumeFailed);
    w.input(BABY, LinkInput::AudioResumeFailed);
    quiet(&mut w, 1_000);
    loud(&mut w, 3_000);
    quiet(&mut w, 1_000);
    w.advance(1_000);
    assert_eq!(noise_alerts(&w), 1);
}

#[test]
fn a_new_listen_start_begins_the_resume_check_over() {
    let mut w = World::connected();
    w.input(BABY, LinkInput::AudioResumeFailed);
    w.input(BABY, LinkInput::AudioResumeFailed);
    w.input(PARENT, LinkInput::SetListen { enabled: true });
    w.advance(2_000);
    assert_eq!(parent_status(&w).and_then(|s| s.no_sound), None);
    w.input(BABY, LinkInput::AudioResumeFailed);
    assert_eq!(retries(&w), 2, "a fresh attach gets its own retry");
}
