//! Breakthrough and missing data during a pause (`rework-noise-alerting`, requirements "Pause
//! breakthrough" and "Missing data is not quiet"). Loud reports come every 5 s while the noise
//! lasts; the loud time of a report is the span since the one before it, when that gap is at
//! most `STILL_LOUD_MS` (a longer gap between bursts counts as quiet time).

use std::ops::RangeInclusive;

use super::alert_sequence::Run;
use super::common::{at, clocked, quiet_heartbeat_message};
use super::pause::alerts_started;
use super::pause_end::{ended_within, paused_monitor};
use super::soft_window::soft_windows;
use crate::link::*;

const REPORT_EVERY_MS: u64 = 5_000;
/// The tick that follows a report may be the one that acts on it.
const ONE_TICK_MS: u64 = 500;

/// The baby reports loud every 5 s across `span`, both ends included.
fn loud_burst(r: &mut Run, span: RangeInclusive<u64>) {
    for t in span.step_by(REPORT_EVERY_MS as usize) {
        r.advance_to(t);
        r.noise_alert_at(at(t));
    }
}

/// Quiet ended by breakthrough at `at_ms` and the FULL alert started at once (`one-quiet-rule`
/// design D1: no gentle start): vibration and the warning tone now, no gentle window.
fn assert_breakthrough_at(r: &mut Run, at_ms: u64) {
    r.advance_to(at_ms + 3_000);
    assert_eq!(
        ended_within(r, 0, at_ms - 1),
        vec![],
        "Quiet held until {at_ms}"
    );
    assert_eq!(
        ended_within(r, at_ms, at_ms + ONE_TICK_MS),
        vec![PauseEndReason::Breakthrough]
    );
    let started: Vec<_> = alerts_started(r)
        .into_iter()
        .filter(|(t, _, _)| *t >= at_ms)
        .collect();
    assert!(
        matches!(started.as_slice(), [(_, _, false)]),
        "a full alert starts: {started:?}"
    );
    assert!(
        r.tones()
            .iter()
            .any(|(t, i)| (at_ms..=at_ms + ONE_TICK_MS).contains(t) && *i == 0),
        "the warning tone plays at once: {:?}",
        r.alert_events()
    );
    assert!(
        r.channels_due().iter().any(|(t, c)| {
            *c == AlertChannel::Vibration && (at_ms..=at_ms + ONE_TICK_MS).contains(t)
        }),
        "{:?}",
        r.alert_events()
    );
    assert_eq!(soft_windows(r), vec![], "no gentle start follows");
}

#[test]
// spec: parent-alerts/sustained-crying-breaks-through-quiet
fn sixty_s_of_loud_time_in_a_row_ends_quiet_with_a_full_alert() {
    let mut r = paused_monitor();
    loud_burst(&mut r, 120_000..=180_000);
    assert_breakthrough_at(&mut r, 180_000);
}

#[test]
fn bursts_of_20_s_add_up_to_60_s_within_2_minutes() {
    let mut r = paused_monitor();
    for from in [120_000, 160_000, 200_000] {
        loud_burst(&mut r, from..=from + 20_000);
    }
    assert_breakthrough_at(&mut r, 220_000);
}

#[test]
// spec: parent-alerts/link-loss-ends-the-pause-failure
fn a_lost_link_does_not_end_quiet_and_the_connection_alarm_follows_its_own_rules() {
    // Quiet starts at 03:02 (0 s) and runs until 03:12 (600 s); the link is lost at 03:06 (240 s).
    let mut r = paused_monitor();
    r.advance_to(240_000);
    r.connected = false;
    r.advance_to(600_000 + 3_000);
    let lost_at = r
        .timeline
        .iter()
        .find_map(|(t, e)| matches!(e, LinkEvent::LinkLost { .. }).then_some(*t));
    assert!(
        lost_at.is_some_and(|t| (240_000..600_000).contains(&t)),
        "the connection alarm follows its own rules: {lost_at:?}"
    );
    assert_eq!(
        ended_within(&r, 0, 599_999),
        vec![],
        "the loss does not end Quiet"
    );
    assert_eq!(
        ended_within(&r, 600_000, 603_000),
        vec![PauseEndReason::Duration],
        "Quiet still ends at 03:12"
    );
}

#[test]
// spec: parent-alerts/quiet-outlasts-a-short-noise-and-3-minutes-of-quiet
fn forty_s_of_noise_keeps_the_pause_and_starts_no_alert() {
    let mut r = paused_monitor();
    loud_burst(&mut r, 120_000..=160_000);
    r.advance_to(175_000);
    assert_eq!(ended_within(&r, 0, u64::MAX), vec![]);
    assert!(r.channels_due().is_empty(), "{:?}", r.alert_events());
}

/// A heartbeat in which the baby reports quiet.
fn quiet_heartbeat(r: &mut Run, t: u64) {
    r.advance_to(t);
    clocked(&mut r.l, at(t)).on_peer_message(quiet_heartbeat_message(at(t)), &mut Vec::new());
}

#[test]
// spec: parent-alerts/no-reports-are-not-quiet-failure
fn missing_reports_do_not_end_the_pause_through_quiet() {
    let mut r = Run::quiet(&[(super::alert_sequence::NOW, super::alert_sequence::NOW)]);
    r.noise_alert_at(at(0));
    r.input_at(at(0), super::pause_end::start_pause());
    r.noise_alert_at(at(60_000));
    quiet_heartbeat(&mut r, 70_000);
    // The baby unit then sends nothing for 3 minutes.
    r.advance_to(250_000);
    assert_eq!(ended_within(&r, 0, u64::MAX), vec![]);
}

#[test]
// spec: parent-alerts/a-weak-connection-does-not-end-quiet-failure
fn reaching_connection_level_1_does_not_end_quiet_and_the_status_applies() {
    // A link that never connected reaches level 1 after 20 s without a sign of life.
    let mut r = paused_monitor();
    r.connected = false;
    r.advance_to(35_000);
    assert_eq!(ended_within(&r, 0, u64::MAX), vec![], "Quiet runs on");
    let level_1 = r
        .timeline
        .iter()
        .any(|(_, e)| matches!(e, LinkEvent::Status { status } if status.level == 1));
    assert!(level_1, "the connection status is unchanged by Quiet");
}

#[test]
// spec: parent-alerts/quiet-outlasts-a-short-noise-and-3-minutes-of-quiet
fn forty_s_of_noise_and_3_minutes_of_quiet_leave_quiet_running() {
    let mut r = paused_monitor();
    r.quiet_reports_every_10_s();
    loud_burst(&mut r, 120_000..=160_000);
    r.advance_to(160_000 + 180_000 + 5_000);
    assert_eq!(ended_within(&r, 0, u64::MAX), vec![]);
    assert!(r.channels_due().is_empty(), "{:?}", r.alert_events());
}

/// Loud reports every second across `span` in a burst (the gaps between bursts exceed
/// the 13 s "still loud" limit, so they count as quiet time).
fn loud_every_second(r: &mut Run, span: RangeInclusive<u64>) {
    for t in span.step_by(1_000) {
        r.noise_alert_at(at(t));
    }
}

#[test]
// spec: parent-alerts/sustained-crying-breaks-through-quiet
fn the_breakthrough_needs_60_0_s_of_loud_time_not_59_9() {
    // 59.9 s: the last report 100 ms short of 60 s.
    let mut short = paused_monitor();
    loud_every_second(&mut short, 120_000..=179_000);
    short.noise_alert_at(at(179_900));
    short.advance_to(185_000);
    assert_eq!(
        ended_within(&short, 0, u64::MAX),
        vec![],
        "59.9 s is not enough"
    );
    // 60.0 s.
    let mut enough = paused_monitor();
    loud_every_second(&mut enough, 120_000..=180_000);
    enough.advance_to(185_000);
    assert_eq!(
        ended_within(&enough, 0, u64::MAX),
        vec![PauseEndReason::Breakthrough]
    );
}

#[test]
// spec: parent-alerts/sustained-crying-breaks-through-quiet
fn the_breakthrough_counts_60_s_within_a_span_of_120_0_s_not_120_1_s() {
    // Two bursts of 30 s, 60 s apart; the second ends 120.0 s after the first began.
    let mut inside = paused_monitor();
    loud_every_second(&mut inside, 10_000..=40_000);
    loud_every_second(&mut inside, 100_000..=130_000);
    inside.advance_to(135_000);
    assert_eq!(
        ended_within(&inside, 0, u64::MAX),
        vec![PauseEndReason::Breakthrough]
    );
    // 120.1 s: the first burst loses 0.1 s out of the span.
    let mut outside = paused_monitor();
    loud_every_second(&mut outside, 10_000..=40_000);
    loud_every_second(&mut outside, 100_100..=130_100);
    outside.advance_to(135_000);
    assert_eq!(ended_within(&outside, 0, u64::MAX), vec![]);
}

#[test]
// spec: parent-alerts/sustained-crying-breaks-through-quiet
fn no_gentle_start_follows_a_breakthrough() {
    let mut r = paused_monitor();
    loud_every_second(&mut r, 120_000..=180_000);
    // The child quiets down; 3 minutes later it cries again: a normal alert, not a gentle one.
    let again = 180_000 + 180_000;
    r.noise_alert_at(at(again));
    r.advance_to(again + 3_000);
    assert_eq!(soft_windows(&r), vec![]);
    let started: Vec<_> = alerts_started(&r)
        .into_iter()
        .filter(|(t, _, _)| *t >= again)
        .collect();
    assert!(
        matches!(started.as_slice(), [(t, _, false)] if *t == again),
        "{started:?}"
    );
}
