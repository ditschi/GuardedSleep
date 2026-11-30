//! Cooldown, budget and the budget clamping the grant.

use crate::common::*;
use crate::support::{
    HOLD_MS, chime_done, data, denied, full_talks, last_peer_status, last_state, level,
    playback_calls, press, release, room, start_talk, talk_world,
};
use guardedsleep_core::link::{LinkAction, LinkInput};
use guardedsleep_core::protocol::TalkDenyReason;
use guardedsleep_core::talk::{TalkEndReason, TalkState};

/// A short talk: press, chime, grant, hold `ms`, release; then `after` ms of quiet room.
fn short_talk(w: &mut World, ms: u64, after: u64) {
    start_talk(w, 0.01);
    level(w, ms, 0.01, Some(0.3));
    release(w);
    room(w, after, 0.01);
}

/// The wait the baby named in its first denial, which is the cooldown.
fn cooldown_wait_ms(w: &World) -> u64 {
    let Some(Some(TalkDenyReason::Cooldown { retry_in_ms })) = denied(w).first().copied() else {
        panic!("{:?}", denied(w));
    };
    retry_in_ms
}

/// The wait the baby named in its last denial, which is the budget.
fn budget_wait_ms(w: &World) -> u64 {
    let Some(Some(TalkDenyReason::Budget { retry_in_ms })) = denied(w).last().copied() else {
        panic!("{:?}", denied(w));
    };
    retry_in_ms
}

#[test]
fn after_a_talk_the_baby_denies_until_the_gate_ran_unpaused_for_ten_seconds() {
    let mut w = talk_world();
    short_talk(&mut w, 2_000, 1_000);
    // Tail until 2 s after the playback ended, then 10 s cooldown.
    press(&mut w);
    let retry_in_ms = cooldown_wait_ms(&w);
    assert!((10_000..=12_000).contains(&retry_in_ms), "{retry_in_ms}");
    assert!(last_peer_status(&w).talk_retry_in_ms.is_some());
    // The status goes back to no wait when the cooldown is over, and a new talk passes.
    room(&mut w, retry_in_ms + 500, 0.01);
    assert_eq!(last_peer_status(&w).talk_retry_in_ms, None);
    let grants = data(&w, BABY, "talk_grant").len();
    start_talk(&mut w, 0.01);
    assert_eq!(data(&w, BABY, "talk_grant").len(), grants + 1);
}

#[test]
fn a_long_hold_time_lengthens_the_cooldown() {
    let mut w = talk_world();
    w.input(
        BABY,
        LinkInput::SetNoiseGate {
            threshold: 0.2,
            hold_ms: 15_000,
        },
    );
    short_talk(&mut w, 1_000, 3_000);
    press(&mut w);
    let retry_in_ms = cooldown_wait_ms(&w);
    assert!(retry_in_ms > 11_000, "hold + 1 s, not 10 s: {retry_in_ms}");
}

#[test]
fn the_budget_is_ninety_seconds_of_pause_in_ten_minutes_and_the_parent_sees_when_it_frees_up() {
    let mut w = talk_world();
    // Three talks of the full 30 s with the cooldown between them: 3 x 32 s of pause.
    full_talks(&mut w, 3);
    press(&mut w);
    let retry_in_ms = budget_wait_ms(&w);
    assert!(
        retry_in_ms > 100_000 && retry_in_ms <= 600_000,
        "{retry_in_ms}"
    );
    assert!(last_peer_status(&w).talk_retry_in_ms.is_some());
    // Noise detection keeps running while the talk is denied.
    let alerts = noise_alerts(&w);
    level(&mut w, 1_000, 0.6, None);
    assert_eq!(noise_alerts(&w), alerts + 1);
}

#[test]
fn chained_presses_by_one_or_two_parents_cannot_blind_the_gate_for_long() {
    let mut w = talk_world();
    let cry_at = w.now + 180_000;
    let mut first_alert: Option<u64> = None;
    let mut pause_ms = 0u64;
    let mut cycles = 0;
    while w.now < cry_at + 420_000 {
        // Press, let go after a second, press again as soon as the button is up.
        press(&mut w);
        let cry = w.now >= cry_at;
        let rms = if cry { 0.6 } else { 0.01 };
        level(&mut w, 700, rms, None);
        chime_done(&mut w);
        w.input(PARENT, LinkInput::TalkMicAttached);
        let started = w.now;
        level(&mut w, 1_000, rms, Some(0.3));
        release(&mut w);
        level(&mut w, 200, rms, Some(0.3));
        pause_ms += w.now - started;
        if first_alert.is_none() && noise_alerts(&w) > 0 {
            first_alert = Some(w.now);
        }
        cycles += 1;
    }
    let first_alert = first_alert.expect("the cry reached the parents");
    assert!(cycles > 20, "{cycles} cycles");
    // One talk limit plus the tail plus the cooldown after the cry started (plus the hold time).
    assert!(first_alert >= cry_at);
    assert!(
        first_alert - cry_at <= 30_000 + 2_000 + 10_000 + HOLD_MS + 1_000,
        "{} ms",
        first_alert - cry_at
    );
    let _ = pause_ms;
}

#[test]
fn a_nearly_used_budget_shortens_the_grant_and_its_deadline_ends_the_talk_with_limit() {
    let mut w = talk_world();
    // Two full talks: about 0.6 + 30 + 2 s of pause each.
    full_talks(&mut w, 2);
    let grants_before = data(&w, BABY, "talk_grant").len();
    let granted = start_talk(&mut w, 0.01);
    let grants = data(&w, BABY, "talk_grant");
    assert_eq!(grants.len(), grants_before + 1);
    let max_ms = grants.last().unwrap().1["max_ms"].as_u64().unwrap();
    // 90 s minus about 65 s used minus the chime timeout and the tail: well under 30 s.
    assert!((18_000..=22_500).contains(&max_ms), "{max_ms}");
    // The lease ends at the clamped deadline, and the parent sees the limit.
    let lease = playback_calls(&w).into_iter().rev().find(|c| c.1).unwrap();
    assert_eq!(lease.2, granted + max_ms);
    level(&mut w, max_ms - 500, 0.01, Some(0.3));
    assert!(!matches!(last_state(&w), Some(TalkState::Ended { .. })));
    level(&mut w, 1_000, 0.01, Some(0.3));
    assert_eq!(
        last_state(&w),
        Some(TalkState::Ended {
            reason: TalkEndReason::Limit
        })
    );
    assert!(!playback_calls(&w).last().unwrap().1);
}

#[test]
fn chained_talks_never_pause_the_gate_for_more_than_ninety_seconds_in_ten_minutes() {
    let mut w = talk_world();
    let mut pauses: Vec<(u64, Option<u64>)> = Vec::new();
    let mut paused_since: Option<u64> = None;
    // The parent holds every talk to its end, as often as the baby lets it.
    let end = w.now + 900_000;
    while w.now < end {
        press(&mut w);
        for _ in 0..400 {
            level(&mut w, 100, 0.01, Some(0.3));
            if w.nodes[PARENT]
                .talk_actions
                .iter()
                .any(|(_, a)| matches!(a, LinkAction::SetTalkMic { enabled: true, .. }))
                && matches!(last_state(&w), Some(TalkState::Talking { .. }) | None)
            {
                w.input(PARENT, LinkInput::TalkMicAttached);
            }
            let paused = last_peer_status(&w).noise_paused == Some(true);
            match (paused, paused_since) {
                (true, None) => paused_since = Some(w.now),
                (false, Some(s)) => {
                    pauses.push((s, Some(w.now)));
                    paused_since = None;
                }
                _ => {}
            }
            if matches!(
                last_state(&w),
                Some(TalkState::Ended { .. } | TalkState::Denied { .. })
            ) {
                break;
            }
        }
        release(&mut w);
        level(&mut w, 1_000, 0.01, None);
    }
    assert!(pauses.len() >= 8, "{} pauses", pauses.len());
    for (start, _) in &pauses {
        let used: u64 = pauses
            .iter()
            .filter_map(|(s, e)| Some((*s, (*e)?)))
            .map(|(s, e)| e.min(start + 600_000).saturating_sub(s.max(*start)))
            .sum();
        // The status shows the pause with the tick of the platform feed: allow its 100 ms steps.
        assert!(
            used <= 90_000 + 100 * pauses.len() as u64,
            "{used} ms from {start}"
        );
    }
}
