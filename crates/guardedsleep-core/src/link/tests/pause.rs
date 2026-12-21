//! The pause (`rework-noise-alerting`, design D5): one control that acknowledges the running
//! event, can be changed or ended from the banner and undone shortly after a pause on the monitor.
//! It evolves the earlier fixed-length pause (`pause_acked`): same state, new inputs.

use super::alert_sequence::{AFTER_60, NOW, Run};
use super::common::at;
use crate::link::constants::PAUSE_DEFAULT_MS;
use crate::link::*;

const START_MS: u64 = 3_000;
const TEN_MINUTES_MS: u64 = PAUSE_DEFAULT_MS;

fn start_pause() -> LinkInput {
    LinkInput::StartPause
}

fn pause_started(r: &Run) -> Vec<(u64, u64)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::PauseStarted { until_ms } => Some((*t, *until_ms)),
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
// spec: parent-alerts/quiet-during-a-running-alert
fn a_tap_during_an_alert_pauses_for_10_minutes_and_stops_the_sequence() {
    let mut r = Run::new(NOW, NOW);
    r.input_at(at(START_MS), start_pause());
    r.advance_to(130_000);
    assert_eq!(
        pause_started(&r),
        vec![(START_MS, START_MS + TEN_MINUTES_MS)]
    );
    // Nothing of the alert sequence between the tap and the breakthrough (the loud reports go
    // on); the full alert starts at the breakthrough itself.
    let broke_through = pause_ended(&r)[0].0;
    let before = |t: &u64| *t > START_MS && *t < broke_through;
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
// spec: parent-alerts/quiet-during-a-running-alert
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

fn quiet_monitor_with_pause() -> Run {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(0), start_pause());
    r
}

#[test]
// spec: parent-alerts/a-tap-on-the-quiet-chip-ends-quiet
fn ending_from_the_banner_ends_the_pause_at_once_and_alerts_are_active() {
    let mut r = quiet_monitor_with_pause();
    r.input_at(at(60_000), LinkInput::EndPause);
    assert_eq!(pause_ended(&r), vec![(60_000, PauseEndReason::Manual)]);
    r.noise_alert_at(at(61_000));
    r.advance_to(64_000);
    assert!(!r.channels_due().is_empty(), "{:?}", r.alert_events());
}
