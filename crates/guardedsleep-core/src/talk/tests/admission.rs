//! The arbitration of one talk: the rate, one talker and the tail.

use super::{at, ms};
use crate::protocol::TalkDenyReason;
use crate::talk::{RateLimit, TALK_MAX_MS, TalkArbiter};

#[test]
fn the_rate_limit_counts_denied_requests_too() {
    let mut rate = RateLimit::default();
    assert_eq!(rate.admit(at(0)), Ok(()));
    assert_eq!(rate.admit(at(999)), Err(TalkDenyReason::Rate));
    // The denied request at 999 restarts the second.
    assert_eq!(rate.admit(at(1_500)), Err(TalkDenyReason::Rate));
    assert_eq!(rate.admit(at(2_500)), Ok(()));
}

#[test]
fn one_talker_and_a_tail_that_blocks_nobody() {
    let mut a = TalkArbiter::default();
    assert_eq!(a.admit(at(0)), Ok(ms(TALK_MAX_MS)));
    a.begin_pause(at(0), 0);
    assert!(a.is_paused());
    assert_eq!(a.admit(at(1_000)), Err(TalkDenyReason::Busy));
    // Playback ends at 5 s; the tail runs to 7 s and denies nobody.
    a.playback_ended(at(5_000));
    assert!(a.is_paused());
    assert_eq!(a.blocked(at(5_500)), None);
    assert!(!a.tick(at(6_999)));
    assert!(a.tick(at(7_000)));
    assert!(!a.tick(at(7_001)), "the end of a pause is reported once");
    assert!(!a.is_paused());
    assert_eq!(a.admit(at(7_001)), Ok(ms(TALK_MAX_MS)));
}

#[test]
fn a_talk_inside_the_tail_charges_the_old_pause_and_goes_on_paused() {
    let mut a = TalkArbiter::default();
    a.begin_pause(at(0), 0);
    a.playback_ended(at(5_000));
    a.begin_pause(at(6_000), 1);
    assert_eq!(
        a.used(at(6_000)),
        ms(6_000),
        "the old pause up to the new start"
    );
    assert!(a.is_paused());
    assert_eq!(a.admit(at(6_500)), Err(TalkDenyReason::Busy));
}

#[test]
fn a_dropped_talker_does_not_block_the_next_grant_and_is_charged_to_the_budget() {
    let mut a = TalkArbiter::default();
    a.begin_pause(at(0), 0);
    assert_eq!(a.admit(at(1_000)), Err(TalkDenyReason::Busy));
    a.link_dropped(at(5_000));
    // The gate stays paused for the tail, yet the other link is admitted at once.
    assert!(a.is_paused());
    assert_eq!(a.admit(at(5_500)), Ok(ms(TALK_MAX_MS)));
    a.begin_pause(at(5_500), 1);
    assert_eq!(a.used(at(5_500)), ms(5_500), "A's pause up to B's start");
    assert_eq!(a.talker_for(1), crate::protocol::Talker::You);
    assert_eq!(a.talker_for(0), crate::protocol::Talker::Other);
}

#[test]
fn a_dropped_talker_blocks_nobody_after_the_tail() {
    let mut a = TalkArbiter::default();
    a.begin_pause(at(0), 0);
    a.link_dropped(at(5_000));
    assert!(a.tick(at(7_000)));
    assert_eq!(a.admit(at(7_000)), Ok(ms(TALK_MAX_MS)));
}

#[test]
fn a_talk_requested_right_after_a_slip_is_granted() {
    // spec: talk-back/talk-again-right-after-a-slip
    let mut a = TalkArbiter::default();
    a.begin_pause(at(0), 0);
    // The parent let go at 00:05; the tail of the speaker runs to 00:07.
    a.playback_ended(at(5_000));
    // At 00:06 the parent holds again: no wait.
    assert_eq!(a.admit(at(6_000)), Ok(ms(TALK_MAX_MS)));
}
