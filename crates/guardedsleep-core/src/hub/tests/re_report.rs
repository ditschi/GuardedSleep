//! The re-report after an alert (`alarm-on-intermittent-crying`, slice 3): inside the event window
//! a short sound is sent as a marked continuation of the same event, and a sound that lasts the
//! hold becomes an unmarked full alarm. Times are ms into the scenario ("T"); the baby samples
//! every 100 ms, a sample at T covers 100 ms, hold 5 s, window 30 s, threshold 0.01.
// aihealth: disable=primitive_obsession -- the helpers take clock readings and event numbers in ms and plain integers, like the fake-clock tests they serve

use super::super::test_support::*;
use super::super::*;
use serde_json::Value;

/// The scenario clock starts here, after the hub's own set-up.
const BASE: u64 = 2_000;

/// One `noise_alert` of link 0: when (T), its event number and its marker, as sent.
#[derive(Debug, PartialEq)]
struct Alert {
    at: u64,
    seq: Option<u64>,
    reopen: Option<Value>,
}

fn alert(at: u64, seq: u64, reopen: Option<bool>) -> Alert {
    Alert {
        at,
        seq: Some(seq),
        reopen: reopen.map(Value::Bool),
    }
}

/// A hub of one trusted parent with threshold 0.01, hold 5 s and window 30 s.
fn hub_of_one() -> BabyHub {
    let mut hub = started_hub(1);
    pin(&mut hub, id(0));
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    hub.handle(
        1_000,
        HubInput::Shared {
            input: crate::link::LinkInput::SetNoiseGate {
                threshold: 0.01,
                hold_ms: 5_000,
                window_ms: Some(30_000),
            },
        },
    );
    hub
}

/// What the baby hears: loud on `[start, end)` (ms), quiet otherwise, until `until` (ms).
struct Sound<'a> {
    loud: &'a [(u64, u64)],
    until: u64,
    /// The link to the parent dies at this T.
    lost_at: Option<u64>,
}

/// The `noise_alert` a send action carries, if it is one.
fn alert_in(t: u64, action: &LinkAction) -> Option<Alert> {
    let LinkAction::SendData { text, .. } = action else {
        return None;
    };
    let v = serde_json::from_str::<Value>(text).ok()?;
    (v["type"] == "noise_alert").then(|| Alert {
        at: t,
        seq: v["event"]["seq"].as_u64(),
        reopen: v.get("reopen").cloned(),
    })
}

fn alerts_of(hub: &mut BabyHub, sound: &Sound) -> Vec<Alert> {
    let mut found = Vec::new();
    for t in (0..=sound.until).step_by(100) {
        if sound.lost_at == Some(t) {
            lose(hub, id(0));
        }
        let now = BASE + t;
        let is_loud = sound.loud.iter().any(|&(s, e)| (s..e).contains(&t));
        let rms = if is_loud { 0.9 } else { 0.001 };
        let mut actions = hub.handle(now, HubInput::AudioLevel { rms });
        actions.extend(tick(hub, now));
        found.extend(
            of_link(&actions, id(0))
                .into_iter()
                .filter_map(|a| alert_in(t, a)),
        );
    }
    found
}

/// The alerts of the first alarm, a re-report at 50.9 s and a full alarm (event 2) at `full_at`.
fn with_full_alarm_at(full_at: u64) -> Vec<Alert> {
    vec![
        first(),
        alert(50_900, 1, Some(true)),
        alert(full_at, 2, None),
    ]
}

/// A full alarm (cry 0 to 8 s: opens at 4.9 s, quiet at 9.9 s) and then `then`.
fn after_the_alert(then: &[(u64, u64)], until: u64) -> Vec<Alert> {
    let mut loud = vec![(0, 8_000)];
    loud.extend_from_slice(then);
    alerts_of(
        &mut hub_of_one(),
        &Sound {
            loud: &loud,
            until,
            lost_at: None,
        },
    )
}

fn first() -> Alert {
    alert(4_900, 1, None)
}

// spec: audio-monitoring/short-sound-after-an-alert-is-re-reported
// spec: link-supervision/re-report-carries-the-marker
// spec: link-supervision/normal-alert-has-no-marker
#[test]
fn a_sound_of_1_2_s_at_50_s_is_re_reported_with_the_same_event() {
    assert_eq!(
        after_the_alert(&[(50_000, 51_200)], 60_000),
        vec![first(), alert(50_900, 1, Some(true))]
    );
}

// spec: audio-monitoring/first-re-report-after-the-alert-is-not-delayed
#[test]
fn the_first_re_report_is_not_delayed() {
    assert_eq!(
        after_the_alert(&[(12_000, 13_200)], 20_000),
        vec![first(), alert(12_900, 1, Some(true))]
    );
}

// spec: audio-monitoring/event-window-boundary
#[test]
fn a_sound_reaching_1_s_at_127_8_s_is_a_re_report() {
    // The last loud sample of the full alarm is 7.9 s: 119.9 s before.
    assert_eq!(
        after_the_alert(&[(126_900, 128_100)], 135_000),
        vec![first(), alert(127_800, 1, Some(true))]
    );
}

// spec: audio-monitoring/event-window-boundary
#[test]
fn a_sound_reaching_1_s_at_127_9_s_reports_nothing() {
    // It starts a new event only if it lasts the hold time; a re-report cannot come back
    // after 120.0 s. The failing side today is the 127.8 s test above.
    assert_eq!(
        after_the_alert(&[(127_000, 128_200)], 135_000),
        vec![first()]
    );
}

// spec: audio-monitoring/re-report-does-not-extend-the-event-window
#[test]
fn a_re_report_does_not_extend_the_event_window() {
    // Re-report at 120.0 s (sound 119.1 to 121.0); a sound reaching 1 s at 130 s is no
    // re-report and nothing else.
    assert_eq!(
        after_the_alert(&[(119_100, 121_100), (129_100, 130_300)], 140_000),
        vec![first(), alert(120_000, 1, Some(true))]
    );
}

// spec: audio-monitoring/cough-inside-the-event-window-failure-guard
#[test]
fn a_cough_of_0_8_s_inside_the_event_window_sends_nothing() {
    // The cough alone sends nothing. Its loud time stays in W, so the next sound adds to it
    // (design: loud time since the gate turned quiet, within W): 0.8 s + 0.2 s reports at 70.1 s.
    assert_eq!(after_the_alert(&[(50_000, 50_800)], 80_000), vec![first()]);
    let got = after_the_alert(&[(50_000, 50_800), (70_000, 71_000)], 80_000);
    assert_eq!(got, vec![first(), alert(70_100, 1, Some(true))]);
}

// spec: audio-monitoring/no-alert-before-failure-guard
#[test]
fn a_sound_of_1_s_without_an_earlier_alert_stays_quiet() {
    let sound = Sound {
        loud: &[(50_000, 51_000), (70_000, 71_200)],
        until: 80_000,
        lost_at: None,
    };
    assert_eq!(alerts_of(&mut hub_of_one(), &sound), Vec::<Alert>::new());
}

// spec: audio-monitoring/loud-time-of-the-first-cry-does-not-count
#[test]
fn the_re_report_needs_1_s_of_new_loud_time() {
    // 0.9 s is nothing, the tenth sample re-reports.
    assert_eq!(after_the_alert(&[(50_000, 50_900)], 60_000), vec![first()]);
    assert_eq!(
        after_the_alert(&[(50_000, 51_000)], 60_000),
        vec![first(), alert(50_900, 1, Some(true))]
    );
}

// spec: audio-monitoring/sustained-cry-after-an-alert-gives-a-re-report-and-then-a-full-alarm
// spec: link-supervision/full-alarm-inside-the-event-window-has-no-marker
#[test]
fn a_cry_of_6_s_gives_a_re_report_and_then_an_unmarked_full_alarm() {
    assert_eq!(
        after_the_alert(&[(50_000, 56_000)], 60_000),
        with_full_alarm_at(54_900)
    );
}

// spec: audio-monitoring/sustained-cry-after-an-alert-gives-a-re-report-and-then-a-full-alarm
#[test]
fn a_cry_of_4_5_s_gives_only_the_re_report() {
    assert_eq!(
        after_the_alert(&[(50_000, 54_500)], 60_000),
        vec![first(), alert(50_900, 1, Some(true))]
    );
}

// spec: audio-monitoring/sustained-cry-after-an-alert-gives-a-re-report-and-then-a-full-alarm
#[test]
fn the_full_alarm_comes_when_the_stretch_has_lasted_the_hold_not_one_sample_before() {
    // The upgrade is the union with the old rule: stretch of 4.9 s (last sample 54.8) stays a
    // re-report, 5.0 s (last sample 54.9) is a full alarm.
    assert_eq!(
        after_the_alert(&[(50_000, 54_900)], 60_000),
        vec![first(), alert(50_900, 1, Some(true))]
    );
    assert_eq!(
        after_the_alert(&[(50_000, 55_000)], 60_000),
        with_full_alarm_at(54_900)
    );
}

// spec: audio-monitoring/dense-sound-after-an-alert-upgrades-as-today
#[test]
fn a_dense_sound_after_an_alert_upgrades_at_t0_plus_5_s_not_7_9_s() {
    // 2 s on / 1.5 s off from 50 s: loud 50.0 to 51.9 and 53.5 to 55.4.
    assert_eq!(
        after_the_alert(&[(50_000, 52_000), (53_500, 55_500)], 60_000),
        with_full_alarm_at(55_000)
    );
}

/// Three sounds with gaps under the 2 s release, so one stretch of 5.0 s from 50 s; only the
/// stretch rule can upgrade (the loud time stays under the hold).
fn stretch_with_loud_samples(first_run_ms: u64) -> Vec<Alert> {
    after_the_alert(
        &[
            (50_000, 50_000 + first_run_ms),
            (52_900, 54_000),
            (54_900, 55_100),
        ],
        60_000,
    )
}

// spec: audio-monitoring/dense-sound-after-an-alert-upgrades-as-today
#[test]
fn the_upgrade_needs_half_of_the_hold_as_loud_cover_in_the_stretch() {
    // The cover counts the last 5.0 s without the first sample: 2.4 s (12 + 11 + 2 - 1 samples)
    // gives only the re-report.
    assert_eq!(
        stretch_with_loud_samples(1_200),
        vec![first(), alert(50_900, 1, Some(true))]
    );
    // 2.5 s (one more sample): the stretch rule upgrades at 55.0 s.
    assert_eq!(stretch_with_loud_samples(1_300), with_full_alarm_at(55_000));
}

// spec: audio-monitoring/re-report-at-most-once-per-30-seconds
#[test]
fn a_second_re_report_waits_for_30_s_to_pass() {
    // Re-report at 50.9 s (gate quiet at 53.1 s); a sound of 2 s at 60 s is held back and its
    // loud time stays; a knock at 80.8 s (29.9 s later) reports nothing.
    let held = after_the_alert(
        &[(50_000, 51_200), (60_000, 62_000), (80_800, 80_900)],
        90_000,
    );
    assert_eq!(held, vec![first(), alert(50_900, 1, Some(true))]);
    // At 80.9 s (30.0 s) the knock re-reports, for the same event.
    let due = after_the_alert(
        &[(50_000, 51_200), (60_000, 62_000), (80_900, 81_000)],
        90_000,
    );
    assert_eq!(
        due,
        vec![
            first(),
            alert(50_900, 1, Some(true)),
            alert(80_900, 1, Some(true))
        ]
    );
}

// spec: audio-monitoring/crying-all-night-gives-at-most-four-re-reports-per-event-window-failure-guard
#[test]
fn a_sound_every_20_s_gives_re_reports_at_least_30_s_apart_and_at_most_four() {
    let sounds: Vec<(u64, u64)> = (1..=6)
        .map(|i| (i * 20_000 - 10_000, i * 20_000 - 8_800))
        .collect();
    let got: Vec<Alert> = after_the_alert(&sounds[1..], 125_000)
        .into_iter()
        .filter(|a| a.reopen.is_some())
        .collect();
    assert!((1..=4).contains(&got.len()), "{got:?}");
    assert!(
        got.windows(2).all(|w| w[1].at - w[0].at >= 30_000),
        "{got:?}"
    );
}

// spec: audio-monitoring/a-cry-of-minutes-inside-the-event-window-always-reaches-a-full-alarm-failure-guard
#[test]
fn the_30_s_limit_never_holds_back_the_full_alarm() {
    // Re-report at 50.9 s, quiet at 53.1 s, a cry of 3 minutes from 60 s: no second re-report
    // (limit), and the full alarm at 64.9 s.
    assert_eq!(
        after_the_alert(&[(50_000, 51_200), (60_000, 240_000)], 70_000),
        with_full_alarm_at(64_900)
    );
}

// spec: audio-monitoring/re-report-during-an-outage-is-a-missed-sound
#[test]
fn a_re_report_while_the_parent_is_away_is_a_missed_sound() {
    let mut hub = hub_of_one();
    let sound = Sound {
        loud: &[(0, 8_000), (50_000, 51_200)],
        until: 60_000,
        lost_at: Some(30_000),
    };
    alerts_of(&mut hub, &sound);
    // The full alarm at 4.9 s and the re-report at 50.9 s: two entries for the report.
    assert_eq!(hub.alerts.since(0, 0, BASE + 60_000).events.len(), 2);
}

// spec: audio-monitoring/re-report-during-an-outage-is-a-missed-sound
#[test]
fn a_re_report_to_a_trusted_parent_starts_no_missed_events_entry() {
    let mut hub = hub_of_one();
    let sound = Sound {
        loud: &[(0, 8_000), (50_000, 51_200)],
        until: 60_000,
        lost_at: None,
    };
    let got = alerts_of(&mut hub, &sound);
    assert_eq!(got.len(), 2, "the re-report is sent: {got:?}");
    assert_eq!(hub.alerts.since(0, 0, BASE + 60_000).events.len(), 1);
}
