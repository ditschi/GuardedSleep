//! The pause (`rework-noise-alerting`, design D5): one control that acknowledges the running
//! event, can be changed or ended from the banner and undone shortly after a pause on the monitor.
//! It evolves the existing snooze (`snooze_until`, `snooze_acked`): same state, new inputs.

use super::alert_sequence::{AFTER_60, NOW, Run};
use super::common::at;
use crate::link::constants::{PAUSE_DEFAULT_MS, PAUSE_UNDO_A11Y_MS, PAUSE_UNDO_MS};
use crate::link::*;

const START_MS: u64 = 3_000;
const TEN_MINUTES_MS: u64 = PAUSE_DEFAULT_MS;
const THIRTY_MINUTES_MS: u64 = 1_800_000;

fn start_pause() -> LinkInput {
    LinkInput::StartPause {
        duration_ms: PAUSE_DEFAULT_MS,
        undo_extended: false,
    }
}

fn pause_started(r: &Run) -> Vec<(u64, u64, Option<u64>)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::PauseStarted {
                until_ms,
                undo_until_ms,
            } => Some((*t, *until_ms, *undo_until_ms)),
            _ => None,
        })
        .collect()
}

/// The events that start a noise alert: `(time, event id, soft)`.
pub(super) fn alerts_started(r: &Run) -> Vec<(u64, u64, bool)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::NoiseAlertStarted { event_id, soft, .. } => Some((*t, *event_id, *soft)),
            _ => None,
        })
        .collect()
}

pub(super) fn pause_ended(r: &Run) -> Vec<(u64, PauseEndReason)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::PauseEnded { reason } => Some((*t, *reason)),
            _ => None,
        })
        .collect()
}

#[test]
// spec: parent-alerts/one-tap-pauses-for-10-minutes
fn a_tap_during_an_alert_pauses_for_10_minutes_and_stops_the_sequence() {
    let mut r = Run::new(NOW, NOW);
    r.input_at(at(START_MS), start_pause());
    r.advance_to(130_000);
    assert_eq!(
        pause_started(&r),
        vec![(START_MS, START_MS + TEN_MINUTES_MS, None)]
    );
    // Nothing of the alert sequence between the tap and the breakthrough (the loud reports go
    // on); the soft alert after the breakthrough may sound after 20 s of loud time.
    let broke_through = pause_ended(&r)[0].0;
    let before = |t: &u64| *t > START_MS && *t <= broke_through;
    assert!(
        r.tones().iter().map(|(t, _)| t).all(|t| !before(t)),
        "{:?}",
        r.alert_events()
    );
    assert!(
        r.steps().iter().map(|(t, _)| t).all(|t| !before(t)),
        "{:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/pause-counts-as-a-reaction
fn pausing_before_a_delayed_sound_means_the_sound_never_starts() {
    let mut r = Run::after_settings(&[(NOW, AFTER_60)]);
    r.input_at(at(20_000), start_pause());
    r.advance_to(130_000);
    assert!(
        !r.channels_due()
            .iter()
            .any(|(_, c)| *c == AlertChannel::Sound),
        "{:?}",
        r.alert_events()
    );
    assert!(r.tones().is_empty(), "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/pause-from-a-running-alert
fn a_pause_from_a_running_alert_offers_no_undo() {
    let mut r = Run::new(NOW, NOW);
    r.input_at(at(START_MS), start_pause());
    assert_eq!(pause_started(&r).len(), 1);
    assert_eq!(pause_started(&r)[0].2, None);
    // Undo does nothing: the pause stays.
    r.input_at(at(START_MS + 1_000), LinkInput::UndoPause);
    assert_eq!(pause_ended(&r), vec![]);
}

fn quiet_monitor_with_pause() -> Run {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(0), start_pause());
    r
}

#[test]
// spec: parent-alerts/paused-by-mistake
fn undo_within_8_s_ends_the_pause_and_alerts_are_active_again() {
    let mut r = quiet_monitor_with_pause();
    assert_eq!(
        pause_started(&r),
        vec![(0, TEN_MINUTES_MS, Some(PAUSE_UNDO_MS))]
    );
    r.input_at(at(PAUSE_UNDO_MS), LinkInput::UndoPause);
    assert_eq!(pause_ended(&r), vec![(PAUSE_UNDO_MS, PauseEndReason::Undo)]);
    // Active again: a noise alert starts the sequence.
    r.noise_alert_at(at(PAUSE_UNDO_MS + 1_000));
    r.advance_to(PAUSE_UNDO_MS + 4_000);
    assert!(!r.channels_due().is_empty(), "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/paused-by-mistake
fn undo_after_the_window_does_nothing() {
    let mut r = quiet_monitor_with_pause();
    r.input_at(at(PAUSE_UNDO_MS + 1_000), LinkInput::UndoPause);
    assert_eq!(pause_ended(&r), vec![]);
    r.noise_alert_at(at(PAUSE_UNDO_MS + 2_000));
    r.advance_to(PAUSE_UNDO_MS + 6_000);
    assert!(r.channels_due().is_empty(), "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/banner-changes-the-duration
fn the_banner_counts_a_new_duration_from_the_moment_it_is_picked() {
    let mut r = quiet_monitor_with_pause();
    r.input_at(
        at(240_000),
        LinkInput::ChangePause {
            duration_ms: THIRTY_MINUTES_MS,
        },
    );
    let changed: Vec<u64> = r
        .timeline
        .iter()
        .filter_map(|(_, e)| match e {
            LinkEvent::PauseChanged { until_ms } => Some(*until_ms),
            _ => None,
        })
        .collect();
    assert_eq!(changed, vec![240_000 + THIRTY_MINUTES_MS]);
}

#[test]
// spec: parent-alerts/banner-ends-the-pause
fn ending_from_the_banner_ends_the_pause_at_once_and_alerts_are_active() {
    let mut r = quiet_monitor_with_pause();
    r.input_at(at(60_000), LinkInput::EndPause);
    assert_eq!(pause_ended(&r), vec![(60_000, PauseEndReason::Manual)]);
    r.noise_alert_at(at(61_000));
    r.advance_to(64_000);
    assert!(!r.channels_due().is_empty(), "{:?}", r.alert_events());
}

#[test]
fn a_screen_reader_gets_30_s_to_undo() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(
        at(0),
        LinkInput::StartPause {
            duration_ms: PAUSE_DEFAULT_MS,
            undo_extended: true,
        },
    );
    assert_eq!(
        pause_started(&r),
        vec![(0, TEN_MINUTES_MS, Some(PAUSE_UNDO_A11Y_MS))]
    );
    r.input_at(at(PAUSE_UNDO_MS + 1_000), LinkInput::UndoPause);
    assert_eq!(
        pause_ended(&r),
        vec![(PAUSE_UNDO_MS + 1_000, PauseEndReason::Undo)]
    );
}
