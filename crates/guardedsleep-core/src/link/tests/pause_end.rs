//! How a pause ends and how it comes back after a restart (`rework-noise-alerting`, requirements
//! "Pause end time and expiry" and "Quiet rule after noise during a pause"). The pause ends at
//! the first of 2 minutes of quiet after the last loud report or the end of its duration.

use super::alert_sequence::{NOW, Run};
use super::common::at;
use super::pause::{alerts_started, pause_ended};
use crate::link::constants::PAUSE_DEFAULT_MS;
use crate::link::*;

const TEN_MINUTES_MS: u64 = PAUSE_DEFAULT_MS;

pub(super) fn start_pause() -> LinkInput {
    LinkInput::StartPause {
        duration_ms: PAUSE_DEFAULT_MS,
        undo_extended: false,
    }
}

/// A parent whose monitor runs with the default setting and a 10-minute pause that starts at 0.
pub(super) fn paused_monitor() -> Run {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(0), start_pause());
    r
}

/// The reasons the pause ended with, and when (`(time, reason)`).
pub(super) fn ended_within(r: &Run, from_ms: u64, to_ms: u64) -> Vec<PauseEndReason> {
    pause_ended(r)
        .into_iter()
        .filter(|(t, _)| (from_ms..=to_ms).contains(t))
        .map(|(_, reason)| reason)
        .collect()
}

/// Runs past the end of the 10-minute pause: it ended by its duration and nothing alerted.
fn assert_duration_end_without_alert(r: &mut Run) {
    r.advance_to(TEN_MINUTES_MS + 3_000);
    assert_eq!(
        pause_ended(r),
        vec![(TEN_MINUTES_MS, PauseEndReason::Duration)]
    );
    assert!(r.channels_due().is_empty(), "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/pause-survives-a-restart
fn a_restored_pause_ends_at_its_stored_end_time() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(
        at(1_000),
        LinkInput::RestorePause {
            until_ms: TEN_MINUTES_MS,
            noise_seen: false,
        },
    );
    // Noise during the restored pause stays silent; it is too late for the quiet rule to end it.
    r.noise_alert_at(at(560_000));
    r.advance_to(570_000);
    assert!(r.channels_due().is_empty(), "{:?}", r.alert_events());
    r.advance_to(TEN_MINUTES_MS + 1_000);
    assert_eq!(
        pause_ended(&r),
        vec![(TEN_MINUTES_MS, PauseEndReason::Duration)]
    );
}

#[test]
// spec: parent-alerts/expired-pause-after-a-restart-failure
fn a_pause_whose_end_time_has_passed_is_not_restored() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(
        at(700_000),
        LinkInput::RestorePause {
            until_ms: TEN_MINUTES_MS,
            noise_seen: false,
        },
    );
    assert_eq!(pause_ended(&r), vec![], "an expired pause is not restored");
    r.noise_alert_at(at(701_000));
    r.advance_to(704_000);
    assert!(!r.channels_due().is_empty(), "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/wall-clock-changes-during-a-pause
fn setting_the_phone_clock_back_does_not_move_the_end_of_the_pause() {
    let mut r = paused_monitor();
    r.input_at(at(100_000), LinkInput::WallClock { unix_s: 2_000_000 });
    // One hour back.
    r.input_at(at(200_000), LinkInput::WallClock { unix_s: 1_996_400 });
    r.advance_to(TEN_MINUTES_MS + 1_000);
    assert_eq!(
        pause_ended(&r),
        vec![(TEN_MINUTES_MS, PauseEndReason::Duration)]
    );
}

/// A pause whose duration ends while the last loud report is 5 s old; the loud reports go on at
/// every 5 s from that report until `last_report_ms`. Runs to `until_ms`.
fn soft_end_with_noise_until(last_report_ms: u64, until_ms: u64) -> Run {
    let mut r = paused_monitor();
    for t in (TEN_MINUTES_MS - 5_000..=last_report_ms).step_by(5_000) {
        r.noise_alert_at(at(t));
    }
    r.advance_to(until_ms);
    r
}

/// A duration end with one soft alert starting at the end; returns the channels due from then on.
fn assert_soft_alert_at_the_end(r: &Run) -> Vec<(u64, AlertChannel)> {
    assert_eq!(ended_within(r, 0, u64::MAX), vec![PauseEndReason::Duration]);
    assert_eq!(
        alerts_started(r),
        vec![(TEN_MINUTES_MS, 1, true)],
        "the alert after a duration end is soft"
    );
    r.channels_due()
        .into_iter()
        .filter(|(t, _)| *t >= TEN_MINUTES_MS)
        .collect()
}

fn assert_no_tone_from_the_end(r: &Run) {
    assert!(
        r.tones().iter().all(|(t, _)| *t < TEN_MINUTES_MS),
        "{:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/pause-ends-while-noise-continues
// spec: parent-alerts/pause-ends-while-the-child-is-still-making-sounds
fn the_pause_ends_with_a_soft_alert_and_the_tone_follows_after_20_s_of_loud_time() {
    // The accumulator is seeded with the last loud report, 5 s before the end; the reports go on.
    let r = soft_end_with_noise_until(TEN_MINUTES_MS + 45_000, TEN_MINUTES_MS + 50_000);
    let due = assert_soft_alert_at_the_end(&r);
    assert_eq!(
        due.first(),
        Some(&(TEN_MINUTES_MS, AlertChannel::Vibration)),
        "{:?}",
        r.alert_events()
    );
    // 20 s of loud time counted from the seed: 5 s before the end, so at 15 s after it.
    let first_tone = TEN_MINUTES_MS + 15_000;
    let tones: Vec<u64> = r.tones().into_iter().map(|(t, _)| t).collect();
    assert!(
        tones.iter().all(|t| *t >= first_tone),
        "no tone before 20 s of loud time: {:?}",
        r.alert_events()
    );
    assert!(
        tones.iter().any(|t| *t < first_tone + 6_000),
        "the tone follows: {:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/pause-ends-while-noise-continues
fn a_loud_report_13_s_before_the_end_still_starts_a_soft_alert_with_vibration_and_no_tone() {
    let mut r = paused_monitor();
    r.noise_alert_at(at(TEN_MINUTES_MS - 13_000));
    r.advance_to(TEN_MINUTES_MS + 3_000);
    let due = assert_soft_alert_at_the_end(&r);
    assert_eq!(
        due,
        vec![(TEN_MINUTES_MS, AlertChannel::Vibration)],
        "{:?}",
        r.alert_events()
    );
    assert_no_tone_from_the_end(&r);
}

#[test]
// spec: parent-alerts/pause-ends-while-noise-continues
fn a_soft_alert_after_a_pause_end_never_sounds_when_the_noise_stops() {
    let r = soft_end_with_noise_until(TEN_MINUTES_MS + 5_000, TEN_MINUTES_MS + 180_000);
    assert_eq!(
        alerts_started(&r),
        vec![(TEN_MINUTES_MS, 1, true)],
        "{:?}",
        r.alert_events()
    );
    assert_no_tone_from_the_end(&r);
}

#[test]
// spec: parent-alerts/noise-stopped-14-s-before-the-pause-ends
fn the_pause_ends_without_an_alert_when_the_last_loud_report_is_14_s_old() {
    let mut r = paused_monitor();
    r.noise_alert_at(at(TEN_MINUTES_MS - 14_000));
    assert_duration_end_without_alert(&mut r);
}

#[test]
// spec: parent-alerts/pause-ends-after-2-minutes-of-quiet
fn a_pause_from_an_event_ends_2_minutes_after_the_last_loud_report() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.quiet_reports_every_10_s();
    r.noise_alert_at(at(0));
    r.input_at(at(0), start_pause());
    r.noise_alert_at(at(60_000));
    r.advance_to(185_000);
    assert_eq!(
        ended_within(&r, 179_000, 181_000),
        vec![PauseEndReason::Quiet]
    );
    assert_eq!(ended_within(&r, 0, 178_999), vec![]);
    // Noise alerts are active again.
    r.noise_alert_at(at(190_000));
    r.advance_to(193_000);
    assert!(!r.channels_due().is_empty(), "{:?}", r.alert_events());
}

#[test]
// spec: parent-alerts/duration-ends-in-quiet
fn a_pause_with_no_noise_ends_at_the_end_of_its_duration_without_an_alert() {
    let mut r = paused_monitor();
    assert_duration_end_without_alert(&mut r);
}

#[test]
// spec: parent-alerts/quiet-rule-waits-for-noise
fn a_pause_on_the_monitor_ends_through_quiet_only_after_noise() {
    let mut r = paused_monitor();
    r.quiet_reports_every_10_s();
    // Silent until 02:00: quiet alone does not end the pause.
    r.advance_to(125_000);
    assert_eq!(pause_ended(&r), vec![]);
    // Noise from 02:00 to 03:00, then quiet.
    for t in [120_000, 150_000, 180_000] {
        r.noise_alert_at(at(t));
    }
    r.advance_to(310_000);
    assert_eq!(ended_within(&r, 0, 299_000), vec![]);
    assert_eq!(
        ended_within(&r, 299_000, 301_000),
        vec![PauseEndReason::Quiet]
    );
}

#[test]
fn a_noise_exactly_at_the_end_of_the_pause_is_not_paused() {
    let mut r = paused_monitor();
    r.noise_alert_at(at(600_000));
    assert_eq!(
        r.tones().first(),
        Some(&(600_000, 0)),
        "{:?}",
        r.alert_events()
    );
}
