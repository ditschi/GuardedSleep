//! The arbitration of one talk: the rate, one talker, the tail and the cooldown.

use super::{at, ms};
use crate::protocol::TalkDenyReason;
use crate::talk::arbiter::cooldown;
use crate::talk::{RateLimit, TALK_MAX_MS, TalkArbiter};
use crate::time::DurationMs;

pub(super) const HOLD: DurationMs = DurationMs::new(800);

#[test]
fn the_cooldown_is_ten_seconds_or_hold_plus_one() {
    assert_eq!(cooldown(ms(800)), ms(10_000));
    assert_eq!(cooldown(ms(9_000)), ms(10_000));
    assert_eq!(cooldown(ms(9_001)), ms(10_001));
    assert_eq!(cooldown(ms(15_000)), ms(16_000));
}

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
fn one_talker_a_tail_then_the_cooldown() {
    let mut a = TalkArbiter::default();
    assert_eq!(a.admit(at(0), HOLD), Ok(ms(TALK_MAX_MS)));
    a.begin_pause(at(0), 0);
    assert!(a.is_paused());
    assert_eq!(a.admit(at(1_000), HOLD), Err(TalkDenyReason::Busy));
    // Playback ends at 5 s; the tail runs to 7 s, the cooldown to 17 s.
    a.playback_ended(at(5_000));
    assert!(a.is_paused());
    assert_eq!(
        a.admit(at(5_500), HOLD),
        Err(TalkDenyReason::Cooldown {
            retry_in_ms: 1_500 + 10_000
        })
    );
    assert!(!a.tick(at(6_999), HOLD));
    assert!(a.tick(at(7_000), HOLD));
    assert!(
        !a.tick(at(7_001), HOLD),
        "the end of a pause is reported once"
    );
    assert!(!a.is_paused());
    assert_eq!(
        a.admit(at(8_000), HOLD),
        Err(TalkDenyReason::Cooldown { retry_in_ms: 9_000 })
    );
    assert_eq!(a.admit(at(17_000), HOLD), Ok(ms(TALK_MAX_MS)));
}

#[test]
fn a_long_hold_time_lengthens_the_cooldown() {
    let mut a = TalkArbiter::default();
    a.begin_pause(at(0), 0);
    a.playback_ended(at(0));
    assert!(a.tick(at(2_000), ms(15_000)));
    assert_eq!(
        a.admit(at(2_000), ms(15_000)),
        Err(TalkDenyReason::Cooldown {
            retry_in_ms: 16_000
        })
    );
    assert_eq!(a.admit(at(18_000), ms(15_000)), Ok(ms(TALK_MAX_MS)));
}

#[test]
fn blocked_reports_the_cooldown_but_not_a_running_talk() {
    let mut a = TalkArbiter::default();
    assert_eq!(a.blocked(at(0), HOLD), None);
    a.begin_pause(at(0), 0);
    assert_eq!(
        a.blocked(at(1_000), HOLD),
        None,
        "a running talk is not a wait"
    );
    a.playback_ended(at(1_000));
    assert!(matches!(
        a.blocked(at(1_500), HOLD),
        Some(TalkDenyReason::Cooldown { .. })
    ));
    assert!(a.tick(at(3_000), HOLD));
    assert_eq!(
        a.blocked(at(3_000), HOLD),
        Some(TalkDenyReason::Cooldown {
            retry_in_ms: 10_000
        })
    );
    assert_eq!(a.blocked(at(13_000), HOLD), None);
}

#[test]
fn a_dropped_talker_does_not_block_the_next_grant_and_is_charged_to_the_budget() {
    let mut a = TalkArbiter::default();
    a.begin_pause(at(0), 0);
    assert_eq!(a.admit(at(1_000), HOLD), Err(TalkDenyReason::Busy));
    a.link_dropped(at(5_000));
    // The gate stays paused for the tail, yet the other link is admitted at once.
    assert!(a.is_paused());
    assert_eq!(a.admit(at(5_500), HOLD), Ok(ms(TALK_MAX_MS)));
    a.begin_pause(at(5_500), 1);
    assert_eq!(a.used(at(5_500)), ms(5_500), "A's pause up to B's start");
    assert_eq!(a.talker_for(1), crate::protocol::Talker::You);
    assert_eq!(a.talker_for(0), crate::protocol::Talker::Other);
}

#[test]
fn a_dropped_talker_starts_no_cooldown() {
    let mut a = TalkArbiter::default();
    a.begin_pause(at(0), 0);
    a.link_dropped(at(5_000));
    assert!(a.tick(at(7_000), HOLD));
    assert_eq!(a.admit(at(7_000), HOLD), Ok(ms(TALK_MAX_MS)));
}

#[test]
fn a_talk_requested_right_after_a_slip_is_granted() {
    // spec: talk-back/talk-again-right-after-a-slip
    let mut a = TalkArbiter::default();
    a.begin_pause(at(0), 0);
    // The parent let go at 00:05; the tail of the speaker runs to 00:07.
    a.playback_ended(at(5_000));
    // At 00:06 the parent holds again: no cooldown, no wait.
    assert_eq!(a.admit(at(6_000), HOLD), Ok(ms(TALK_MAX_MS)));
}
