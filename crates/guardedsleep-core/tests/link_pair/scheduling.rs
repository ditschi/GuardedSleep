//! When the next attempt starts: resets of the backoff, its caps and the 20 s abandonment.

use crate::common::*;
use crate::support::{advance_ms_to, close_times};
use guardedsleep_core::link::{LinkAction, LinkInput, LinkState};

/// Media is blocked and the baby sits 5 s into the 15 s wait before its seventh attempt.
fn in_the_15_second_wait() -> World {
    let mut w = World::blocked_media();
    w.advance_by(175_000, 100);
    assert_eq!(w.live_attempts(BABY), 0, "waiting, no attempt is live");
    assert_eq!(
        w.now - close_times(&w, BABY).last().copied().expect("closed"),
        5_000,
        "5 s into the wait"
    );
    w
}

/// Node `n` executed `create_attempt` at exactly `at` after log position `mark`.
fn created_at(w: &World, n: usize, mark: usize, at: u64) -> bool {
    w.nodes[n].attempt_log[mark..]
        .iter()
        .any(|(t, a)| *t == at && matches!(a, LinkAction::CreateAttempt { .. }))
}

#[test]
fn network_available_during_the_15_second_wait_creates_the_attempt_in_the_same_input() {
    // spec: link-supervision/wi-fi-returns
    let mut w = in_the_15_second_wait();
    let m = w.nodes[BABY].attempt_log.len();
    let t = w.now;
    w.input(BABY, LinkInput::NetworkAvailable);
    assert!(created_at(&w, BABY, m, t), "create_attempt after 0 ms");
}

#[test]
fn a_reopened_mailbox_or_a_new_peer_session_ends_the_wait_at_once() {
    // spec: link-supervision/other-reset-triggers
    let mut w = in_the_15_second_wait();
    let (m, t) = (w.nodes[BABY].attempt_log.len(), w.now);
    w.server_restart();
    assert!(created_at(&w, BABY, m, t), "mailbox reopened: 0 ms");

    let mut w = in_the_15_second_wait();
    let (m, t) = (w.nodes[BABY].attempt_log.len(), w.now);
    w.restart(PARENT, 77);
    assert!(
        created_at(&w, BABY, m, t),
        "peer confirms a new session: 0 ms"
    );
}

/// The distinct start times of the baby's attempts (an offer that crosses a request replaces its
/// attempt within the same second).
fn attempt_starts(w: &World) -> Vec<u64> {
    let mut starts: Vec<u64> = Vec::new();
    for c in &w.nodes[BABY].create_times {
        if starts.last().is_none_or(|last| c - last > 1_000) {
            starts.push(*c);
        }
    }
    starts
}

#[test]
fn after_ten_minutes_the_cap_is_30_seconds_and_a_verified_attempt_resets_it() {
    // spec: link-supervision/long-outage-cap
    let mut w = World::blocked_media();
    w.advance_by(1_500_000, 500);
    let starts = attempt_starts(&w);
    // Each attempt lives 20 s; the gap before the next one follows its close.
    let gaps: Vec<(u64, u64)> = starts
        .windows(2)
        .map(|p| (p[0] + 20_000, p[1] - p[0] - 20_000))
        .collect();
    assert!(gaps.iter().any(|(close, _)| *close > 700_000), "{gaps:?}");
    for (close, gap) in &gaps {
        if *close < 590_000 {
            assert!(
                *gap <= 15_600,
                "gap {gap} after the close at {close}: {gaps:?}"
            );
        } else if *close > 620_000 {
            assert!(
                (30_000..=30_600).contains(gap),
                "gap {gap} after the close at {close}: {gaps:?}"
            );
        }
    }
    // A verified attempt resets the backoff: the next loss is answered with an attempt at once.
    w.block_media = false;
    w.advance(60_000);
    w.assert_both_connected();
    // Lose the link, then keep the media blocked: the gaps start again at 0, 1 s, ...
    w.block_media = true;
    w.nodes[PARENT].alive = false;
    w.advance(30_000);
    w.nodes[PARENT].alive = true;
    w.advance(200_000);
    let t = w.nodes[BABY].create_times.clone();
    let loss = t
        .iter()
        .rev()
        .find(|c| **c < 1_560_000)
        .copied()
        .unwrap_or(0);
    let later: Vec<u64> = t.iter().filter(|c| **c > loss).copied().collect();
    let gaps: Vec<u64> = later
        .windows(2)
        .filter(|p| p[1] - p[0] > 1_000)
        .map(|p| p[1] - p[0])
        .collect();
    // Start to start: 20 s open plus the gap 0, 1, 2, 4, 8, 15 s.
    assert_eq!(
        gaps[..6],
        [20_000, 21_000, 22_000, 24_000, 28_000, 35_000],
        "{t:?}"
    );
}

#[test]
fn an_attempt_that_never_verifies_is_open_at_19_999_ms_and_closed_at_20_000_ms() {
    // spec: link-supervision/unverified-attempt-is-abandoned
    let mut w = World::blocked_media();
    w.advance_by(1_000, 100);
    for n in [BABY, PARENT] {
        let created = w.nodes[n].create_times[0];
        assert_eq!(w.now.min(created), created, "node {n} created its attempt");
    }
    let created = [BABY, PARENT].map(|n| w.nodes[n].create_times[0]);
    let later = created[0].max(created[1]);
    advance_ms_to(&mut w, later + 19_999);
    for n in [BABY, PARENT] {
        let open = w.nodes[n].create_times[0] + 19_999 <= w.now;
        assert!(open);
        assert!(
            !close_times(&w, n)
                .iter()
                .any(|t| *t <= w.nodes[n].create_times[0] + 19_999),
            "node {n}: still open 19 999 ms after create_attempt"
        );
    }
    w.advance_by(2, 1);
    for n in [BABY, PARENT] {
        let c = w.nodes[n].create_times[0];
        assert!(
            close_times(&w, n).contains(&(c + 20_000)),
            "node {n}: close_attempt at {}, got {:?}",
            c + 20_000,
            close_times(&w, n)
        );
    }
    assert_ne!(w.state(BABY), LinkState::Connected);
}
