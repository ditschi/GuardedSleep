//! The pause never lasts longer than 30 minutes, whatever the platform asks for or restores
//! (`rework-noise-alerting`, "Pause is capped at 30 minutes").

use super::alert_sequence::{NOW, Run};
use super::common::at;
use crate::link::constants::PAUSE_MAX_MS;
use crate::link::*;

/// Every pause end the core announced, started, changed or restored, in order.
fn announced_ends(r: &Run) -> Vec<u64> {
    r.timeline
        .iter()
        .filter_map(|(_, e)| match e {
            LinkEvent::PauseStarted { until_ms, .. } | LinkEvent::PauseChanged { until_ms } => {
                Some(*until_ms)
            }
            _ => None,
        })
        .collect()
}

fn start(duration_ms: u64) -> LinkInput {
    LinkInput::StartPause {
        duration_ms,
        undo_extended: false,
    }
}

#[test]
// spec: parent-alerts/an-over-long-quiet-request-is-capped
fn a_pause_of_24_hours_ends_after_30_minutes() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(1_000), start(86_400_000));
    assert_eq!(announced_ends(&r), vec![1_000 + PAUSE_MAX_MS]);
}

#[test]
fn the_banner_cannot_stretch_a_pause_past_30_minutes() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(0), start(600_000));
    r.input_at(
        at(240_000),
        LinkInput::ChangePause {
            duration_ms: 86_400_000,
        },
    );
    assert_eq!(announced_ends(&r), vec![600_000, 240_000 + PAUSE_MAX_MS]);
}

#[test]
// spec: parent-alerts/a-restored-quiet-end-far-in-the-future-is-capped
fn a_restored_end_time_a_year_away_is_capped_from_the_restart_moment() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(
        at(5_000),
        LinkInput::RestorePause {
            until_ms: 5_000 + 365 * 86_400_000,
            noise_seen: false,
        },
    );
    assert_eq!(announced_ends(&r), vec![5_000 + PAUSE_MAX_MS]);
    r.advance_to(5_000 + PAUSE_MAX_MS + 1_000);
    let ended: Vec<_> = r
        .timeline
        .iter()
        .filter(|(_, e)| matches!(e, LinkEvent::PauseEnded { .. }))
        .map(|(t, _)| *t)
        .collect();
    assert_eq!(ended, vec![5_000 + PAUSE_MAX_MS]);
}

#[test]
// spec: parent-alerts/an-extreme-value-does-not-overflow-quiet
fn the_largest_numbers_do_not_overflow_and_end_after_30_minutes() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(2_000), start(u64::MAX));
    r.input_at(
        at(3_000),
        LinkInput::ChangePause {
            duration_ms: u64::MAX,
        },
    );
    r.input_at(
        at(4_000),
        LinkInput::RestorePause {
            until_ms: u64::MAX,
            noise_seen: false,
        },
    );
    // "+10 min" on an end that is already at the cap stays at 30 minutes from now.
    r.input_at(at(5_000), LinkInput::ExtendPause);
    assert_eq!(
        announced_ends(&r),
        vec![
            2_000 + PAUSE_MAX_MS,
            3_000 + PAUSE_MAX_MS,
            4_000 + PAUSE_MAX_MS,
            5_000 + PAUSE_MAX_MS
        ]
    );
}
