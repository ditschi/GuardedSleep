//! The gentle start (`one-quiet-rule` slice 1, design D2): for 10 minutes after Quiet ended at
//! its time, a new alert is gentle. Display and vibration start at once; tone and audio wait for
//! 20 s of loud time within 60 s. The length is fixed: no setting. (Module and core names keep
//! `soft`, design D1.)

use super::alert_sequence::{AFTER_30, NOW, Run};
use super::common::at;
use super::pause::{alerts_started, pause_ended};
use super::pause_end::start_pause;
use crate::link::constants::{PAUSE_DEFAULT_MS, SOFT_LOUD_MS, SOFT_LOUD_SPAN_MS, SOFT_WINDOW_MS};
use crate::link::*;
use crate::time::MonoMs;

/// The "02:00 after the window opened" of the scenarios: the noise starts this long after.
const TWO_MINUTES_MS: u64 = 120_000;

/// Sends a noise alert at every `every_ms` from `from_ms` to `to_ms`, both included.
fn loud(r: &mut Run, span: Span) {
    for t in (span.from_ms..=span.to_ms).step_by(span.every_ms as usize) {
        r.noise_alert_at(at(t));
    }
}

/// Noise alerts at every `every_ms` from `from_ms` to `to_ms`.
#[derive(Clone, Copy)]
struct Span {
    from_ms: u64,
    to_ms: u64,
    every_ms: u64,
}

fn span(from_ms: u64, to_ms: u64, every_ms: u64) -> Span {
    Span {
        from_ms,
        to_ms,
        every_ms,
    }
}

/// Quiet starts at 0 and ends at its time (600 s). Returns when it ended.
fn quiet_end(r: &mut Run) -> u64 {
    r.input_at(at(0), start_pause());
    r.advance_to(PAUSE_DEFAULT_MS + 5_000);
    let ended = pause_ended(r);
    assert!(
        matches!(ended.as_slice(), [(_, PauseEndReason::Duration)]),
        "{ended:?}"
    );
    ended[0].0
}

pub(super) fn a_run(settings: &[(ChannelPlan, ChannelPlan)]) -> (Run, u64) {
    let mut r = Run::quiet(settings);
    let ended = quiet_end(&mut r);
    (r, ended)
}

pub(super) fn soft_windows(r: &Run) -> Vec<(u64, u64)> {
    r.timeline
        .iter()
        .filter_map(|(t, e)| match e {
            LinkEvent::SoftWindowOpened { until_ms } => Some((*t, *until_ms)),
            _ => None,
        })
        .collect()
}

/// Tones that play at or after `from_ms`.
fn tones_from(r: &Run, from: MonoMs) -> Vec<(u64, u64)> {
    r.tones()
        .into_iter()
        .filter(|(t, _)| *t >= from.as_millis())
        .collect()
}

/// The alerts that started at or after `from_ms`, as `(time, event, soft)`.
fn alerts_from(r: &Run, from: MonoMs) -> Vec<(u64, u64, bool)> {
    alerts_started(r)
        .into_iter()
        .filter(|(t, _, _)| *t >= from.as_millis())
        .collect()
}

/// The channels that became due at or after `from_ms`.
fn due_from(r: &Run, from: MonoMs) -> Vec<(u64, AlertChannel)> {
    r.channels_due()
        .into_iter()
        .filter(|(t, _)| *t >= from.as_millis())
        .collect()
}

/// The alert that started at `from_ms` is a normal one: the tone plays at once.
#[track_caller]
fn assert_normal_alert_at(r: &Run, from: MonoMs) {
    let from_ms = from.as_millis();
    let started = alerts_from(r, from);
    assert!(
        matches!(started.as_slice(), [(t, _, false)] if *t == from_ms),
        "{started:?} {:?}",
        r.alert_events()
    );
    assert_eq!(
        tones_from(r, from).first(),
        Some(&(from_ms, 0)),
        "{:?}",
        r.alert_events()
    );
}

#[test]
fn the_soft_constants_match_the_decided_values() {
    assert_eq!(SOFT_LOUD_MS, 20_000);
    assert_eq!(SOFT_LOUD_SPAN_MS, 60_000);
    assert_eq!(SOFT_WINDOW_MS, 600_000);
}

#[test]
// spec: parent-alerts/gentle-start-after-quiet-ended-at-its-time
fn noise_after_a_quiet_end_starts_soft_and_the_tone_comes_after_20_s_of_loud_time() {
    let (mut r, ended) = a_run(&[(NOW, NOW)]);
    assert_eq!(soft_windows(&r), vec![(ended, ended + SOFT_WINDOW_MS)]);
    let start = ended + TWO_MINUTES_MS;
    loud(&mut r, span(start, start + 33_000, 1_000));
    let started = alerts_from(&r, at(start));
    assert!(
        matches!(started.as_slice(), [(t, _, true)] if *t == start),
        "{started:?}"
    );
    let early: Vec<_> = r
        .channels_due()
        .into_iter()
        .filter(|(t, _)| (start..start + 20_000).contains(t))
        .collect();
    assert_eq!(early, vec![(start, AlertChannel::Vibration)]);
    assert_eq!(tones_from(&r, at(start)), vec![(start + 20_000, 0)]);
    let steps: Vec<_> = r.steps().into_iter().filter(|(t, _)| *t >= start).collect();
    assert_eq!(steps, vec![(start + 22_000, 0)]);
}

#[test]
// spec: parent-alerts/short-noise-in-the-gentle-time-failure
fn a_noise_of_15_s_after_a_quiet_end_never_plays_tone_or_audio() {
    let (mut r, ended) = a_run(&[(NOW, NOW)]);
    let start = ended + TWO_MINUTES_MS;
    loud(&mut r, span(start, start + 15_000, 1_000));
    r.advance_to(start + 100_000);
    assert_eq!(tones_from(&r, at(start)), vec![]);
    assert!(r.steps().iter().all(|(t, _)| *t < start), "{:?}", r.steps());
    let due = due_from(&r, at(start));
    assert_eq!(due, vec![(start, AlertChannel::Vibration)]);
}

#[test]
// spec: parent-alerts/bursts-count-together
fn bursts_inside_the_window_add_up_to_20_s_within_60_s() {
    // Bursts of 8 s every 22 s: the gaps stay above STILL_LOUD_MS, so they count as quiet time
    // (the scenario's 12 s gaps would count as loud time under the accumulator rule).
    let (mut r, ended) = a_run(&[(NOW, NOW)]);
    let start = ended + TWO_MINUTES_MS;
    for from in [start, start + 22_000, start + 44_000] {
        loud(&mut r, span(from, from + 8_000, 4_000));
    }
    // 8 s + 8 s + 4 s: the tone plays at the 4th second of the third burst.
    assert_eq!(tones_from(&r, at(start)), vec![(start + 48_000, 0)]);
}

#[test]
// spec: parent-alerts/normal-alert-after-the-gentle-time
fn noise_after_the_window_runs_the_normal_sequence() {
    let (mut r, ended) = a_run(&[(NOW, NOW)]);
    let start = ended + SOFT_WINDOW_MS + 1;
    r.noise_alert_at(at(start));
    r.advance_to(start + 3_000);
    assert_normal_alert_at(&r, at(start));
}

#[test]
// spec: parent-alerts/delays-never-add-up
fn the_setting_s_sound_delay_and_the_soft_loud_time_do_not_add() {
    let (mut r, ended) = a_run(&[(NOW, AFTER_30)]);
    let start = ended + TWO_MINUTES_MS;
    loud(&mut r, span(start, start + 45_000, 1_000));
    let started = alerts_started(&r);
    assert!(
        matches!(started.last(), Some((t, _, true)) if *t == start),
        "the alert is soft: {started:?}"
    );
    // The longer of 20 s of loud time and the 30 s delay applies, not their sum.
    assert_eq!(tones_from(&r, at(start)), vec![(start + 30_000, 0)]);
}

#[test]
// spec: parent-alerts/gentle-time-survives-a-restart
fn a_restored_window_ends_at_its_stored_end_time() {
    let stored_end = 600_000;
    let restore = LinkInput::RestoreSoftWindow {
        until_ms: stored_end,
    };
    let mut inside = Run::quiet(&[(NOW, NOW)]);
    inside.input_at(at(1_000), restore.clone());
    loud(&mut inside, span(300_000, 312_000, 4_000));
    let started = alerts_started(&inside);
    assert!(
        matches!(started.as_slice(), [(300_000, _, true)]),
        "{started:?}"
    );
    assert_eq!(tones_from(&inside, at(300_000)), vec![]);

    let mut after = Run::quiet(&[(NOW, NOW)]);
    after.input_at(at(1_000), restore);
    after.noise_alert_at(at(stored_end + 1_000));
    after.advance_to(stored_end + 4_000);
    assert_normal_alert_at(&after, at(stored_end + 1_000));
}

#[test]
fn a_noise_exactly_at_the_end_of_the_window_runs_the_normal_sequence() {
    let (mut r, ended) = a_run(&[(NOW, NOW)]);
    let start = ended + SOFT_WINDOW_MS;
    r.noise_alert_at(at(start));
    r.advance_to(start + 3_000);
    assert_normal_alert_at(&r, at(start));
}

#[test]
fn a_soft_alert_vibrates_at_once_even_when_the_setting_has_no_vibration() {
    let off = ChannelPlan {
        on: false,
        delay_ms: 0,
    };
    let (mut r, ended) = a_run(&[(off, NOW)]);
    let start = ended + TWO_MINUTES_MS;
    loud(&mut r, span(start, start + 3_000, 1_000));
    let due = due_from(&r, at(start));
    assert_eq!(due, vec![(start, AlertChannel::Vibration)]);
}

#[test]
fn a_restored_window_that_ends_right_now_restores_nothing() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(1_000), LinkInput::RestoreSoftWindow { until_ms: 1_000 });
    assert_eq!(r.l.watch.soft.until, None);
}

#[test]
// spec: parent-alerts/normal-alert-after-the-gentle-time
fn a_noise_1_ms_before_the_end_of_the_gentle_time_is_still_gentle() {
    let (mut r, ended) = a_run(&[(NOW, NOW)]);
    let start = ended + SOFT_WINDOW_MS - 1;
    r.noise_alert_at(at(start));
    r.advance_to(start + 3_000);
    let started = alerts_from(&r, at(start));
    assert!(
        matches!(started.as_slice(), [(t, _, true)] if *t == start),
        "{started:?}"
    );
}

#[test]
// spec: parent-alerts/gentle-start-after-quiet-ended-at-its-time
fn the_gentle_start_is_fixed_whatever_the_old_setting_says() {
    // The old setting (off, or 5 minutes) no longer changes anything: always 10 minutes.
    let mut off = Run::quiet(&[(NOW, NOW)]);
    off.input_at(
        at(0),
        LinkInput::SetSoftAlert {
            enabled: false,
            window_ms: SOFT_WINDOW_MS,
        },
    );
    let ended = quiet_end(&mut off);
    assert_eq!(soft_windows(&off), vec![(ended, ended + SOFT_WINDOW_MS)]);

    let mut short = Run::quiet(&[(NOW, NOW)]);
    short.input_at(
        at(0),
        LinkInput::SetSoftAlert {
            enabled: true,
            window_ms: 300_000,
        },
    );
    let ended = quiet_end(&mut short);
    assert_eq!(soft_windows(&short), vec![(ended, ended + SOFT_WINDOW_MS)]);
}

/// Loud reports every second from `start`, `loud_s` seconds long, inside the gentle time.
fn gentle_noise_of(loud_ms: u64) -> (Run, u64) {
    let (mut r, ended) = a_run(&[(NOW, NOW)]);
    let start = ended + TWO_MINUTES_MS;
    loud(&mut r, span(start, start + loud_ms, 100));
    r.advance_to(start + 40_000);
    (r, start)
}

#[test]
// spec: parent-alerts/gentle-start-after-quiet-ended-at-its-time
fn the_tone_needs_20_0_s_of_loud_time_in_60_s_not_19_9() {
    let (short, start) = gentle_noise_of(19_900);
    assert_eq!(
        tones_from(&short, at(start)),
        vec![],
        "19.9 s is not enough"
    );
    let (enough, start) = gentle_noise_of(20_000);
    assert_eq!(tones_from(&enough, at(start)), vec![(start + 20_000, 0)]);
}
