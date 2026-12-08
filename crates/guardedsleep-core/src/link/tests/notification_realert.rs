//! The notification re-alert schedule (`add-watch-and-assistive-alerts` D0, requirement
//! "Notification re-alert"): `NotificationRealertDue` at the alert start and at 20, 40, 60 and
//! 80 s for every preset, at most 5 per event, none after a reaction or the event end. Red until
//! slice 3 green: the variant exists, nothing emits it.

use super::alert_sequence::{NOW, Run};
use super::common::*;
use crate::link::*;

const SCHEDULE: [(u64, u64); 5] = [(0, 0), (20_000, 1), (40_000, 2), (60_000, 3), (80_000, 4)];

fn realerts(r: &Run) -> Vec<(u64, u64)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::NotificationRealertDue { index, .. } => Some((*t, u64::from(*index))),
            _ => None,
        })
        .collect()
}

fn for_preset(preset: AlertPreset) -> Run {
    let s = preset.setting();
    Run::new(s.vibration, s.sound)
}

#[test]
// spec: parent-alerts/wrist-alerted-at-every-step
fn sound_and_vibration_re_alerts_at_the_start_and_every_20_seconds() {
    let mut r = for_preset(AlertPreset::SoundAndVibration);
    r.advance_to(110_000);
    assert_eq!(realerts(&r), SCHEDULE, "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/wrist-alerted-at-every-step
fn screen_only_re_alerts_at_the_same_steps() {
    let mut r = for_preset(AlertPreset::ScreenOnly);
    r.advance_to(110_000);
    assert_eq!(realerts(&r), SCHEDULE, "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/vibrate-only-alerts-the-wrist-at-the-same-steps
fn vibrate_only_re_alerts_at_the_same_steps_as_with_sound() {
    let mut r = for_preset(AlertPreset::VibrateOnly);
    r.advance_to(110_000);
    assert_eq!(realerts(&r), SCHEDULE, "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/vibrate-first-alerts-the-wrist-before-the-sound
fn vibrate_first_re_alerts_from_the_start_though_the_sound_comes_at_60_s() {
    let mut r = for_preset(AlertPreset::VibrateFirst);
    r.advance_to(110_000);
    let first = realerts(&r).first().copied();
    assert_eq!(first, Some((0, 0)), "{:?}", r.alert_events());
    assert_eq!(realerts(&r), SCHEDULE, "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/wrist-alerted-at-every-step
fn an_event_never_re_alerts_more_than_five_times() {
    let mut r = Run::new(NOW, NOW);
    r.advance_to(300_000);
    assert_eq!(realerts(&r).len(), 5, "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/reaction-stops-the-wrist-alerts
fn pause_stops_the_re_alerts() {
    let mut r = Run::new(NOW, NOW);
    r.advance_to(30_000);
    r.input_at(
        at(30_000),
        LinkInput::StartPause {
            duration_ms: PAUSE_DEFAULT_MS,
            undo_extended: false,
        },
    );
    r.advance_to(110_000);
    assert_eq!(realerts(&r), vec![(0, 0), (20_000, 1)]);
}

#[test]
// spec: parent-alerts/reaction-stops-the-wrist-alerts
fn listen_stops_the_re_alerts() {
    let mut r = Run::new(NOW, NOW);
    r.advance_to(30_000);
    r.l.handle(30_000, LinkInput::SetListen { enabled: true });
    r.advance_to(110_000);
    assert_eq!(realerts(&r), vec![(0, 0), (20_000, 1)]);
}

#[test]
// spec: parent-alerts/reaction-stops-the-wrist-alerts
fn the_event_end_stops_the_re_alerts() {
    let mut r = Run::new(NOW, NOW);
    // The noise stops at 10 s: the event ends after the quiet time, before the 60 s step.
    r.loud_until = 10_000;
    r.advance_to(200_000);
    assert!(
        realerts(&r).iter().all(|(t, _)| *t <= 40_000),
        "{:?}",
        r.timeline
    );
    assert_eq!(realerts(&r).first(), Some(&(0, 0)), "{:?}", r.timeline);
}
