use super::*;

/// 2026-12-05T03:12:05Z, 03:12:47Z and 21:00:00Z in Unix milliseconds.
const T_0312_05: u64 = 1_796_440_325_000;
const T_0312_47: u64 = 1_796_440_367_000;
const T_2100_00: u64 = 1_796_504_400_000;

/// An RMS whose dBFS value is `db`.
fn rms_of(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

#[test]
fn the_meter_maps_minus_60_to_minus_10_dbfs_onto_0_to_100() {
    // The scale of `meterFraction` in the UI contract.
    assert_eq!(meter_level(0.0), 0);
    assert_eq!(meter_level(rms_of(-60.0)), 0);
    assert_eq!(meter_level(rms_of(-29.0)), 62);
    assert_eq!(meter_level(rms_of(-25.0)), 70);
    assert_eq!(meter_level(rms_of(-10.0)), 100);
    assert_eq!(meter_level(1.0), 100);
}

#[test]
fn noise_alert_started_payload() {
    // spec: alert-outputs/noise-alert-started-payload
    let json = render_output_json(&OutputEvent::NoiseAlertStarted { level: 62 }, T_0312_05);
    assert_eq!(
        json,
        r#"{"event":"noise_alert_started","ts":"2026-12-05T03:12:05Z","level":62}"#
    );
}

#[test]
fn volume_step_payload() {
    // spec: alert-outputs/volume-step-payload
    let json = render_output_json(&OutputEvent::VolumeStep { step: 2, level: 70 }, T_0312_47);
    assert_eq!(
        json,
        r#"{"event":"volume_step","ts":"2026-12-05T03:12:47Z","step":2,"level":70}"#
    );
}

#[test]
fn alert_ended_by_pause() {
    // spec: alert-outputs/alert-ended-by-pause
    let mut m = OutputMapper::new();
    m.note_noise_level(0.5);
    m.observe(0, &started());
    let out = m.observe(
        10_000,
        &LinkEvent::PauseStarted {
            until_ms: 1_810_000,
        },
    );
    assert_eq!(
        out,
        [
            OutputEvent::NoiseAlertEnded { reacted: true },
            OutputEvent::PauseStarted { in_ms: 1_800_000 }
        ]
    );
    let json = render_output_json(&out[1], T_0312_05);
    assert_eq!(
        json,
        r#"{"event":"pause_started","ts":"2026-12-05T03:12:05Z","until":"2026-12-05T03:42:05Z"}"#
    );
    let ended = render_output_json(&out[0], T_0312_05);
    assert_eq!(
        ended,
        r#"{"event":"noise_alert_ended","ts":"2026-12-05T03:12:05Z","reacted":true}"#
    );
    // The core's own end of that event, later, is not a second copy.
    let later = m.observe(
        300_000,
        &LinkEvent::NoiseEnded {
            event_id: 1,
            last_loud_ms: 20_000,
            ended_ms: 140_000,
            reacted: true,
        },
    );
    assert!(later.is_empty(), "{later:?}");
}

#[test]
fn an_event_that_ends_without_a_pause_is_one_ended_copy() {
    let mut m = OutputMapper::new();
    m.note_noise_level(0.5);
    m.observe(0, &started());
    let out = m.observe(
        200_000,
        &LinkEvent::NoiseEnded {
            event_id: 1,
            last_loud_ms: 20_000,
            ended_ms: 140_000,
            reacted: false,
        },
    );
    assert_eq!(out, [OutputEvent::NoiseAlertEnded { reacted: false }]);
}

fn started() -> LinkEvent {
    LinkEvent::NoiseAlertStarted {
        event_id: 1,
        soft: false,
        test: false,
    }
}

#[test]
fn the_mapper_reports_the_start_with_the_latest_level() {
    let mut m = OutputMapper::new();
    m.note_noise_level(rms_of(-29.0));
    assert_eq!(
        m.observe(0, &started()),
        [OutputEvent::NoiseAlertStarted { level: 62 }]
    );
}

#[test]
fn a_volume_step_carries_the_step_and_the_level_but_a_tone_repeat_nothing() {
    let mut m = OutputMapper::new();
    m.note_noise_level(rms_of(-25.0));
    m.observe(0, &started());
    let step = m.observe(
        42_000,
        &LinkEvent::AlertVolumeStep {
            event_id: 1,
            index: 2,
        },
    );
    assert_eq!(step, [OutputEvent::VolumeStep { step: 2, level: 70 }]);
    let tone = m.observe(
        43_000,
        &LinkEvent::AlertToneDue {
            event_id: 1,
            index: 2,
        },
    );
    assert!(tone.is_empty(), "a tone repeat is not an event: {tone:?}");
}

fn status(level: u8) -> LinkEvent {
    LinkEvent::Status {
        status: crate::link::LinkStatus {
            state: crate::link::LinkState::Reconnecting,
            level,
            key: None,
            cause: None,
            acknowledged_until: None,
            last_alive_ms: None,
            down_since_ms: None,
            next_level_at_ms: None,
            alert_mode: crate::link::AlertMode::Tone,
            ask_loud_child: false,
        },
    }
}

#[test]
fn connection_alarm_stage_payload() {
    // spec: alert-outputs/connection-alarm-stage-payload
    let mut m = OutputMapper::new();
    assert!(
        m.observe(0, &status(1)).is_empty(),
        "level 1 is not an alarm"
    );
    assert_eq!(
        m.observe(1, &status(2)),
        [OutputEvent::ConnectionAlarm { stage: 2 }]
    );
    assert!(
        m.observe(2, &status(2)).is_empty(),
        "a repeat is no new stage"
    );
    let out = m.observe(3, &status(3));
    assert_eq!(out, [OutputEvent::ConnectionAlarm { stage: 3 }]);
    assert_eq!(
        render_output_json(&out[0], T_0312_05),
        r#"{"event":"connection_alarm","ts":"2026-12-05T03:12:05Z","stage":3}"#
    );
}

#[test]
fn baby_battery_low_payload() {
    // spec: alert-outputs/baby-battery-low-payload
    let mut m = OutputMapper::new();
    let out = m.observe(
        0,
        &LinkEvent::LowBattery {
            pct: 10,
            critical: false,
        },
    );
    assert_eq!(
        out,
        [OutputEvent::BabyBatteryLow {
            percent: 10,
            critical: false
        }]
    );
    assert_eq!(
        render_output_json(&out[0], T_0312_05),
        r#"{"event":"baby_battery_low","ts":"2026-12-05T03:12:05Z","percent":10,"critical":false}"#
    );
}

#[test]
fn test_event_payload() {
    // spec: alert-outputs/test-event-payload
    assert_eq!(
        render_output_json(&OutputEvent::Test, T_2100_00),
        r#"{"event":"test","ts":"2026-12-05T21:00:00Z"}"#
    );
}

/// Every variant, built by an exhaustive match so a new variant fails to compile here until its
/// key set is listed.
fn sample(kind: &OutputEvent) -> (OutputEvent, &'static [&'static str]) {
    match kind {
        OutputEvent::NoiseAlertStarted { .. } => (
            OutputEvent::NoiseAlertStarted { level: 5 },
            &["event", "ts", "level"],
        ),
        OutputEvent::VolumeStep { .. } => (
            OutputEvent::VolumeStep { step: 1, level: 5 },
            &["event", "ts", "step", "level"],
        ),
        OutputEvent::NoiseAlertEnded { .. } => (
            OutputEvent::NoiseAlertEnded { reacted: false },
            &["event", "ts", "reacted"],
        ),
        OutputEvent::PauseStarted { .. } => (
            OutputEvent::PauseStarted { in_ms: 60_000 },
            &["event", "ts", "until"],
        ),
        OutputEvent::ConnectionAlarm { .. } => (
            OutputEvent::ConnectionAlarm { stage: 2 },
            &["event", "ts", "stage"],
        ),
        OutputEvent::BabyBatteryLow { .. } => (
            OutputEvent::BabyBatteryLow {
                percent: 9,
                critical: true,
            },
            &["event", "ts", "percent", "critical"],
        ),
        OutputEvent::Test => (OutputEvent::Test, &["event", "ts"]),
    }
}

#[test]
fn payload_carries_no_identifying_data_failure() {
    // spec: alert-outputs/payload-carries-no-identifying-data-failure
    let kinds = [
        OutputEvent::NoiseAlertStarted { level: 0 },
        OutputEvent::VolumeStep { step: 0, level: 0 },
        OutputEvent::NoiseAlertEnded { reacted: true },
        OutputEvent::PauseStarted { in_ms: 0 },
        OutputEvent::ConnectionAlarm { stage: 0 },
        OutputEvent::BabyBatteryLow {
            percent: 0,
            critical: false,
        },
        OutputEvent::Test,
    ];
    for kind in &kinds {
        let (event, keys) = sample(kind);
        let json = render_output_json(&event, T_0312_05);
        let value: serde_json::Value =
            serde_json::from_str(&json).unwrap_or_else(|e| panic!("not JSON ({e}): {json:?}"));
        let mut got: Vec<&str> = value
            .as_object()
            .unwrap_or_else(|| panic!("not an object: {json}"))
            .keys()
            .map(String::as_str)
            .collect();
        let mut want = keys.to_vec();
        got.sort_unstable();
        want.sort_unstable();
        assert_eq!(got, want, "closed key set of {json}");
        assert!(
            !json.contains("device") && !json.contains("room") && !json.contains("name"),
            "{json}"
        );
    }
}

fn step(index: u8) -> LinkEvent {
    LinkEvent::AlertVolumeStep { event_id: 1, index }
}

#[test]
fn a_test_alert_is_no_output_and_opens_no_alert() {
    let mut m = OutputMapper::new();
    let test_alert = LinkEvent::NoiseAlertStarted {
        event_id: 1,
        soft: false,
        test: true,
    };
    assert!(m.observe(0, &test_alert).is_empty());
    assert!(m.observe(1_000, &step(1)).is_empty());
}

#[test]
fn a_volume_step_without_an_open_alert_is_no_output() {
    let mut m = OutputMapper::new();
    assert!(m.observe(0, &step(1)).is_empty());
    m.observe(0, &started());
    m.observe(
        1_000,
        &LinkEvent::NoiseEnded {
            event_id: 1,
            last_loud_ms: 0,
            ended_ms: 1_000,
            reacted: false,
        },
    );
    assert!(m.observe(2_000, &step(2)).is_empty());
}

#[test]
fn the_utc_calendar_is_right_across_leap_days_and_centuries() {
    let cases: [(u64, &str); 9] = [
        (0, "1970-01-01T00:00:00Z"),
        (1_500, "1970-01-01T00:00:01Z"),
        (946_684_799_000, "1999-12-31T23:59:59Z"),
        (951_782_400_000, "2000-02-29T00:00:00Z"),
        (951_868_800_000, "2000-03-01T00:00:00Z"),
        (1_704_067_200_000, "2024-01-01T00:00:00Z"),
        (1_709_164_800_000, "2024-02-29T00:00:00Z"),
        (4_102_444_800_000, "2100-01-01T00:00:00Z"),
        (4_107_542_400_000, "2100-03-01T00:00:00Z"),
    ];
    for (ms, expected) in cases {
        assert_eq!(iso_utc(ms), expected, "ms {ms}");
        let json = render_output_json(&OutputEvent::Test, ms);
        assert!(json.contains(expected), "{json}");
    }
}

#[test]
fn a_day_number_is_written_as_a_calendar_date() {
    let days = [0, 11_016, 20_828, 47_541];
    assert_eq!(
        days.map(civil_date),
        ["1970-01-01", "2000-02-29", "2027-01-10", "2100-03-01"]
    );
}
