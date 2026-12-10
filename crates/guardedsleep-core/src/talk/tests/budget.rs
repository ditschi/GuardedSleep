//! The budget of noise detection a talk may pause within a window.

use super::admission::HOLD;
use super::{at, ms};
use crate::protocol::TalkDenyReason;
use crate::talk::{
    RateLimit, TALK_BUDGET_MS, TALK_BUDGET_WINDOW_MS, TALK_MAX_MS, TALK_MIN_GRANT_MS,
    TALK_NOISE_TAIL_MS, TalkArbiter,
};

/// Milliseconds of paused noise detection in the budget window ending at `now`.
fn used_ms(a: &TalkArbiter, now: u64) -> u64 {
    a.used(at(now)).as_millis()
}

/// A pause as the baby makes it: a chime of `chime` ms, a talk of `talk` ms, the tail.
pub(super) fn pause(a: &mut TalkArbiter, start: u64, chime: u64, talk: u64) -> u64 {
    a.begin_pause(at(start), 0);
    a.playback_ended(at(start + chime + talk));
    let end = start + chime + talk + TALK_NOISE_TAIL_MS;
    assert!(a.tick(at(end), HOLD));
    end
}

#[test]
fn a_talk_released_at_once_still_counts_toward_the_budget() {
    let mut a = TalkArbiter::default();
    pause(&mut a, 1_000, 0, 0);
    // The pause was over at once, and only its 2 s tail is left.
    assert_eq!(used_ms(&a, 3_000), 2_000);
    assert_eq!(used_ms(&a, 60_000), 2_000);
}

#[test]
fn the_budget_clamps_the_third_talk_then_denies_and_says_when_it_frees_up() {
    let mut a = TalkArbiter::default();
    // Two full talks (1.5 s chime, 30 s, 2 s tail = 33.5 s each), 50 s apart.
    assert_eq!(a.admit(at(0), HOLD), Ok(ms(TALK_MAX_MS)));
    pause(&mut a, 0, 1_500, 30_000);
    assert_eq!(a.admit(at(50_000), HOLD), Ok(ms(TALK_MAX_MS)));
    pause(&mut a, 50_000, 1_500, 30_000);
    // 67 s used: 90 - 67 - 3.5 = 19.5 s are left for the voice.
    assert_eq!(used_ms(&a, 100_000), 67_000);
    let max = a.admit(at(100_000), HOLD).unwrap();
    assert_eq!(max, ms(19_500));
    // The worst case (full chime, the whole clamped talk, tail) fills the budget exactly.
    pause(&mut a, 100_000, 1_500, max.as_millis());
    let now = 150_000;
    assert_eq!(used_ms(&a, now), TALK_BUDGET_MS);
    let Err(TalkDenyReason::Budget { retry_in_ms }) = a.admit(at(now), HOLD) else {
        panic!("budget")
    };
    // 8.5 s too much for a 5 s grant: the oldest pause (0..33.5 s) frees up first.
    assert_eq!(retry_in_ms, 600_000 + 8_500 - now);
    assert_eq!(
        a.admit(at(now + retry_in_ms), HOLD),
        Ok(ms(TALK_MIN_GRANT_MS))
    );
    assert!(matches!(
        a.admit(at(now + retry_in_ms - 1), HOLD),
        Err(TalkDenyReason::Budget { .. })
    ));
}

#[test]
fn a_grant_of_exactly_five_seconds_is_the_boundary() {
    // 81 500 ms used leave 90 000 - 81 500 - 3 500 = 5 000 ms: granted, clamped to 5 s.
    let mut a = TalkArbiter::default();
    pause(&mut a, 0, 0, 79_500);
    assert_eq!(used_ms(&a, 100_000), 81_500);
    assert_eq!(a.admit(at(100_000), HOLD), Ok(ms(5_000)));
}

#[test]
fn one_millisecond_less_is_denied_with_a_hint_of_one_millisecond_of_ageing() {
    let mut a = TalkArbiter::default();
    pause(&mut a, 0, 0, 79_501);
    assert_eq!(
        a.admit(at(100_000), HOLD),
        Err(TalkDenyReason::Budget {
            retry_in_ms: 600_000 + 1 - 100_000
        })
    );
    assert_eq!(a.admit(at(600_001), HOLD), Ok(ms(5_000)));
    // The blocked status says the same.
    assert!(matches!(
        a.blocked(at(100_000), HOLD),
        Some(TalkDenyReason::Budget { .. })
    ));
}

#[test]
fn the_budget_hint_walks_over_several_old_pauses() {
    let mut a = TalkArbiter::default();
    // 23 pauses of 4 s (2 s of talk and the tail), 20 s apart: 92 s in the window.
    for i in 0..23 {
        pause(&mut a, i * 20_000, 0, 2_000);
    }
    let now = 460_000;
    let Err(TalkDenyReason::Budget { retry_in_ms }) = a.admit(at(now), HOLD) else {
        panic!("budget");
    };
    // 92 s used, 81.5 s fit: 10.5 s have to age out, 4 s from each of the first two pauses
    // and 2.5 s of the third (it starts at 40 s).
    assert_eq!(used_ms(&a, now), 92_000);
    assert_eq!(retry_in_ms, 600_000 + 40_000 + 2_500 - now);
    assert!(a.admit(at(now + retry_in_ms), HOLD).is_ok());
    assert!(a.admit(at(now + retry_in_ms - 1), HOLD).is_err());
}

#[test]
fn old_pauses_leave_the_window() {
    let mut a = TalkArbiter::default();
    pause(&mut a, 0, 0, 28_000);
    assert_eq!(used_ms(&a, 30_000), 30_000);
    assert_eq!(used_ms(&a, 630_000), 0);
    assert_eq!(a.admit(at(630_000), HOLD), Ok(ms(TALK_MAX_MS)));
    assert!(a.budget.done.is_empty(), "pruned");
}

mod chained {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        /// Whatever the presses do (any gaps, any holds, chimes of any length up to the
        /// timeout), the pauses of every 10-minute window stay within the budget.
        #[test]
        fn pauses_never_exceed_the_budget_in_any_window(
            presses in proptest::collection::vec((0u64..60_000, 0u64..40_000, 0u64..=1_500), 1..120),
            hold in 800u64..15_000,
        ) {
            let mut a = TalkArbiter::default();
            let mut rate = RateLimit::default();
            let mut now = 0u64;
            let mut pauses: Vec<(u64, u64)> = Vec::new();
            for (gap, wanted, chime) in presses {
                now += gap;
                if rate.admit(at(now)).is_err() {
                    continue;
                }
                if let Ok(max) = a.admit(at(now), ms(hold)) {
                    let max = max.as_millis();
                    prop_assert!((TALK_MIN_GRANT_MS..=TALK_MAX_MS).contains(&max));
                    let talk = wanted.min(max);
                    let end = pause(&mut a, now, chime, talk);
                    pauses.push((now, end));
                    now = end;
                }
            }
            // Every window that starts at a pause start (the worst ones) holds at most 90 s.
            for (start, _) in &pauses {
                let used: u64 = pauses
                    .iter()
                    .map(|(s, e)| (*e).min(start + TALK_BUDGET_WINDOW_MS).saturating_sub((*s).max(*start)))
                    .sum();
                prop_assert!(used <= TALK_BUDGET_MS, "{used} ms in the window from {start}");
            }
        }
    }
}

#[test]
fn a_used_up_budget_denies_and_noise_detection_keeps_running() {
    // spec: talk-back/budget-used-up
    let mut a = TalkArbiter::default();
    let mut end = 0;
    // Three full talks of 33.5 s each: 100.5 s of paused noise detection within 10 minutes.
    for start in [0, 34_000, 68_000] {
        end = pause(&mut a, start, 1_500, 30_000);
        assert_eq!(end, start + 33_500);
    }
    // Long after the tail (and any wait after it), the budget alone denies the next request.
    let now = end + 20_000;
    assert!(
        matches!(a.admit(at(now), HOLD), Err(TalkDenyReason::Budget { .. })),
        "the budget denies"
    );
    assert!(
        !a.is_paused(),
        "the noise gate runs while the talk is denied"
    );
}
