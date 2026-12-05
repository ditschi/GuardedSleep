//! Breakthrough and missing data during a pause (`rework-noise-alerting`, requirements "Pause
//! breakthrough" and "Missing data is not quiet"). Loud reports come every 5 s while the noise
//! lasts; the loud time of a report is the span since the one before it, when that gap is at
//! most `STILL_LOUD_MS` (a longer gap between bursts counts as quiet time).

use super::alert_sequence::Run;
use super::common::{at, clocked, quiet_heartbeat_message};
use super::pause::alerts_started;
use super::pause_end::{ended_within, paused_monitor};
use crate::link::*;

const REPORT_EVERY_MS: u64 = 5_000;
/// The tick that follows a report may be the one that acts on it.
const ONE_TICK_MS: u64 = 500;

/// The baby reports loud every 5 s from `from_ms` to `to_ms`, both included.
fn loud_burst(r: &mut Run, from_ms: u64, to_ms: u64) {
    for t in (from_ms..=to_ms).step_by(REPORT_EVERY_MS as usize) {
        r.advance_to(t);
        r.noise_alert_at(at(t));
    }
}

/// The pause ended by breakthrough at `at_ms`, and a soft alert started: display and vibration
/// at once, no warning tone yet (it needs 20 s of loud time, task 3.4).
fn assert_breakthrough_at(r: &mut Run, at_ms: u64) {
    r.advance_to(at_ms + 3_000);
    assert_eq!(
        ended_within(r, 0, at_ms - 1),
        vec![],
        "the pause held until {at_ms}"
    );
    assert_eq!(
        ended_within(r, at_ms, at_ms + ONE_TICK_MS),
        vec![PauseEndReason::Breakthrough]
    );
    let due: Vec<_> = r
        .channels_due()
        .into_iter()
        .filter(|(t, _)| *t >= at_ms)
        .collect();
    assert_eq!(due.len(), 1, "{:?}", r.alert_events());
    assert_eq!(due[0].1, AlertChannel::Vibration);
    assert!((at_ms..=at_ms + ONE_TICK_MS).contains(&due[0].0));
    let started: Vec<_> = alerts_started(r)
        .into_iter()
        .filter(|(t, _, _)| *t >= at_ms)
        .collect();
    assert!(
        matches!(started.as_slice(), [(_, _, true)]),
        "a soft alert starts: {started:?}"
    );
    assert!(
        r.tones().iter().all(|(t, _)| *t < at_ms),
        "no tone right after a breakthrough: {:?}",
        r.alert_events()
    );
}

#[test]
// spec: parent-alerts/loud-for-60-s-ends-the-pause
fn sixty_s_of_loud_time_in_a_row_ends_the_pause_with_a_soft_alert() {
    let mut r = paused_monitor();
    loud_burst(&mut r, 120_000, 180_000);
    assert_breakthrough_at(&mut r, 180_000);
}

#[test]
// spec: parent-alerts/intermittent-noise-breaks-through
fn bursts_of_20_s_add_up_to_60_s_within_2_minutes() {
    let mut r = paused_monitor();
    for from in [120_000, 160_000, 200_000] {
        loud_burst(&mut r, from, from + 20_000);
    }
    assert_breakthrough_at(&mut r, 220_000);
}

#[test]
// spec: parent-alerts/short-noise-keeps-the-pause
fn forty_s_of_noise_keeps_the_pause_and_starts_no_alert() {
    let mut r = paused_monitor();
    loud_burst(&mut r, 120_000, 160_000);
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
    assert!(
        !ended_within(&r, 0, u64::MAX).contains(&PauseEndReason::Quiet),
        "{:?}",
        ended_within(&r, 0, u64::MAX)
    );
}

#[test]
// spec: parent-alerts/link-loss-ends-the-pause-failure
fn reaching_connection_level_1_ends_the_pause_and_the_status_applies() {
    // A link that never connected reaches level 1 after 20 s without a sign of life.
    let mut r = paused_monitor();
    r.connected = false;
    r.advance_to(25_000);
    assert_eq!(
        ended_within(&r, 20_000, 20_000 + ONE_TICK_MS),
        vec![PauseEndReason::LinkLoss]
    );
    let level_1 = r
        .timeline
        .iter()
        .any(|(_, e)| matches!(e, LinkEvent::Status { status } if status.level == 1));
    assert!(level_1, "the connection status is unchanged by the pause");
}
