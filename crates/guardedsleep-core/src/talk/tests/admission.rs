//! The arbitration of one talk: the rate, one talker, the tail and the cooldown.

use crate::protocol::TalkDenyReason;
use crate::talk::{TALK_MAX_MS, TalkArbiter, cooldown_ms};

pub(super) const HOLD: u64 = 800;

#[test]
fn the_cooldown_is_ten_seconds_or_hold_plus_one() {
    assert_eq!(cooldown_ms(800), 10_000);
    assert_eq!(cooldown_ms(9_000), 10_000);
    assert_eq!(cooldown_ms(9_001), 10_001);
    assert_eq!(cooldown_ms(15_000), 16_000);
}

#[test]
fn the_rate_limit_counts_denied_requests_too() {
    let mut a = TalkArbiter::default();
    assert_eq!(a.rate(0), Ok(()));
    assert_eq!(a.rate(999), Err(TalkDenyReason::Rate));
    // The denied request at 999 restarts the second.
    assert_eq!(a.rate(1_500), Err(TalkDenyReason::Rate));
    assert_eq!(a.rate(2_500), Ok(()));
}

#[test]
fn one_talker_a_tail_then_the_cooldown() {
    let mut a = TalkArbiter::default();
    assert_eq!(a.admit(0, HOLD), Ok(TALK_MAX_MS));
    a.begin_pause(0);
    assert!(a.is_paused() && a.talk_running());
    assert_eq!(a.admit(1_000, HOLD), Err(TalkDenyReason::Busy));
    // Playback ends at 5 s; the tail runs to 7 s, the cooldown to 17 s.
    a.playback_ended(5_000);
    assert!(!a.talk_running() && a.is_paused());
    assert_eq!(
        a.admit(5_500, HOLD),
        Err(TalkDenyReason::Cooldown {
            retry_in_ms: 1_500 + 10_000
        })
    );
    assert!(!a.tick(6_999, HOLD));
    assert!(a.tick(7_000, HOLD));
    assert!(!a.tick(7_001, HOLD), "the end of a pause is reported once");
    assert!(!a.is_paused());
    assert_eq!(
        a.admit(8_000, HOLD),
        Err(TalkDenyReason::Cooldown { retry_in_ms: 9_000 })
    );
    assert_eq!(a.admit(17_000, HOLD), Ok(TALK_MAX_MS));
}

#[test]
fn a_long_hold_time_lengthens_the_cooldown() {
    let mut a = TalkArbiter::default();
    a.begin_pause(0);
    a.playback_ended(0);
    assert!(a.tick(2_000, 15_000));
    assert_eq!(
        a.admit(2_000, 15_000),
        Err(TalkDenyReason::Cooldown {
            retry_in_ms: 16_000
        })
    );
    assert_eq!(a.admit(18_000, 15_000), Ok(TALK_MAX_MS));
}

#[test]
fn blocked_reports_the_cooldown_but_not_a_running_talk() {
    let mut a = TalkArbiter::default();
    assert_eq!(a.blocked(0, HOLD), None);
    a.begin_pause(0);
    assert_eq!(a.blocked(1_000, HOLD), None, "a running talk is not a wait");
    a.playback_ended(1_000);
    assert!(matches!(
        a.blocked(1_500, HOLD),
        Some(TalkDenyReason::Cooldown { .. })
    ));
    assert!(a.tick(3_000, HOLD));
    assert_eq!(
        a.blocked(3_000, HOLD),
        Some(TalkDenyReason::Cooldown {
            retry_in_ms: 10_000
        })
    );
    assert_eq!(a.blocked(13_000, HOLD), None);
}
