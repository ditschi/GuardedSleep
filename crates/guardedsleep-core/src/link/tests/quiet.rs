//! Quiet's two endings and its "+10 min" (`one-quiet-rule` slice 1, design D1). Core names keep
//! `pause`; only copy and specs say Quiet.

use super::alert_sequence::{NOW, Run};
use super::common::at;
use super::pause::{alerts_started, pause_ended};
use super::pause_end::{paused_monitor, start_pause};
use crate::link::{LinkEvent, LinkInput, PauseEndReason};

const MIN: u64 = 60_000;

fn changed_ends(r: &Run) -> Vec<u64> {
    r.timeline
        .iter()
        .filter_map(|(_, e)| match e {
            LinkEvent::PauseChanged { until_ms } => Some(*until_ms),
            _ => None,
        })
        .collect()
}

#[test]
// spec: parent-alerts/tap-starts-quiet-for-10-minutes
fn quiet_with_no_alert_running_has_no_undo() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(0), start_pause());
    let undo: Vec<Option<u64>> = r
        .timeline
        .iter()
        .filter_map(|(_, e)| match e {
            LinkEvent::PauseStarted { undo_until_ms, .. } => Some(*undo_until_ms),
            _ => None,
        })
        .collect();
    assert_eq!(undo, vec![None], "Quiet starts without an undo window");
    r.input_at(at(1_000), LinkInput::UndoPause);
    r.advance_to(2_000);
    assert_eq!(pause_ended(&r), vec![], "Undo does nothing any more");
}

#[test]
// not a scenario of its own: the arithmetic behind "Extending Quiet is capped at 30 minutes remaining"
fn each_plus_10_min_adds_10_minutes_to_the_end() {
    let mut r = paused_monitor();
    for _ in 0..3 {
        r.input_at(at(240_000), LinkInput::ExtendPause);
    }
    // End at 10 min; the taps give 20, 30 min (the cap is now + 30 min = 34 min) and 34 min.
    assert_eq!(changed_ends(&r), vec![20 * MIN, 30 * MIN, 34 * MIN]);
}

#[test]
// spec: parent-alerts/extending-quiet-is-capped-at-30-minutes-remaining
fn the_cap_is_30_minutes_from_now_at_the_21_and_20_minute_boundaries() {
    let ext = |tap_ms: u64| {
        let mut r = paused_monitor();
        r.input_at(at(0), LinkInput::ExtendPause);
        r.input_at(at(0), LinkInput::ExtendPause); // end 30 min
        r.input_at(at(tap_ms), LinkInput::ExtendPause);
        changed_ends(&r).last().copied()
    };
    // 21 min remain: 30 + 10 = 40 min would exceed now + 30 min = 39 min.
    assert_eq!(ext(9 * MIN), Some(39 * MIN));
    // 20 min remain: exactly now + 30 min.
    assert_eq!(ext(10 * MIN), Some(40 * MIN));
    // 19 min remain: not capped (30 + 10 = 40 min < now + 30 min = 41 min).
    assert_eq!(ext(11 * MIN), Some(40 * MIN));
}

#[test]
// spec: parent-alerts/a-tap-on-the-quiet-chip-ends-quiet
fn a_chip_tap_ends_quiet_without_a_gentle_start() {
    let mut r = paused_monitor();
    r.input_at(at(300_000), LinkInput::EndPause);
    assert_eq!(pause_ended(&r), vec![(300_000, PauseEndReason::Manual)]);
    assert!(r.channels_due().is_empty());
    r.noise_alert_at(at(400_000));
    r.advance_to(403_000);
    let started = alerts_started(&r);
    assert!(matches!(started.as_slice(), [(_, _, false)]), "{started:?}");
}
