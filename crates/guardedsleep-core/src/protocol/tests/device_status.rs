//! The `device_status` message: validation, normalisation and the unit warnings.

use super::common::{parse, parse_status};
use crate::protocol::{
    CandidateType, DataMessage, DeviceStatus, NetworkType, TalkAudible, TalkStatus, Talker,
    UnitWarning, encode_data_message,
};

#[test]
fn device_status_is_strictly_validated() {
    for (extra, valid) in [
        ("", true),
        (r#","battery_pct":100"#, true),
        (r#","battery_pct":101"#, false),
        (r#","battery_pct":-1"#, false),
        (r#","battery_pct":12.5"#, false),
        (r#","battery_pct":"5""#, false),
        (r#","charging":1"#, false),
        (r#","ringer":"loud""#, false),
        (r#","ringer":3"#, false),
        (r#","dnd":"none""#, false),
        (r#","dnd":"total""#, true),
        (r#","next_alarm_min":1440"#, true),
        (r#","next_alarm_min":1441"#, false),
        (r#","mic_silent":"yes""#, false),
        (r#","unknown_future_field":1"#, true),
    ] {
        assert_eq!(parse_status(extra).is_some(), valid, "{extra}");
    }
}

#[test]
fn the_noise_threshold_stays_inside_the_gate_range() {
    for (value, valid) in [
        ("0.12", true),
        ("1", true),
        ("0.01", true),
        ("0.0018", true),
        ("0.0015", true),
        ("0.001", false),
        ("1.5", false),
        (r#""0.1""#, false),
    ] {
        let extra = format!(r#","noise_threshold":{value}"#);
        assert_eq!(parse_status(&extra).is_some(), valid, "{value}");
    }
}

fn warnings_of(extra: &str) -> Vec<UnitWarning> {
    match parse_status(&format!(",{extra}")) {
        Some(DataMessage::DeviceStatus(s)) => s.unit_warnings,
        other => panic!("{other:?}"),
    }
}

#[test]
fn unit_warnings_are_sorted_and_deduplicated() {
    assert_eq!(warnings_of(r#""unit_warnings":[]"#), vec![]);
    assert_eq!(
        warnings_of(r#""unit_warnings":["not_charging","page_hidden","not_charging"]"#),
        vec![UnitWarning::PageHidden, UnitWarning::NotCharging]
    );
}

#[test]
fn unit_warnings_reject_unknown_words_and_wrong_shapes() {
    for extra in [
        r#""unit_warnings":["bogus"]"#,
        r#""unit_warnings":[1]"#,
        r#""unit_warnings":"page_hidden""#,
        r#""unit_warnings":null"#,
    ] {
        assert!(parse_status(&format!(",{extra}")).is_none(), "{extra}");
    }
}

#[test]
fn unit_warnings_are_capped_at_eight_entries() {
    let eight = r#""unit_warnings":["page_hidden","page_hidden","page_hidden","page_hidden","page_hidden","page_hidden","page_hidden","page_hidden"]"#;
    assert_eq!(warnings_of(eight), vec![UnitWarning::PageHidden]);
    let nine = eight.replace("]", r#","page_hidden"]"#);
    assert!(parse_status(&format!(",{nine}")).is_none());
}

#[test]
fn unit_warnings_encode_in_wire_order_and_are_omitted_when_empty() {
    let enc = |w: Vec<UnitWarning>| {
        encode_data_message(&DataMessage::DeviceStatus(
            DeviceStatus {
                unit_warnings: w,
                ..Default::default()
            }
            .normalized(),
        ))
    };
    assert_eq!(enc(vec![]), r#"{"type":"device_status","v":3}"#);
    assert_eq!(
        enc(vec![
            UnitWarning::MicPermissionLost,
            UnitWarning::WakeLockOff,
            UnitWarning::WakeLockOff
        ]),
        r#"{"type":"device_status","v":3,"unit_warnings":["wake_lock_off","mic_permission_lost"]}"#
    );
}

fn normalized_battery(p: u8) -> u8 {
    DeviceStatus {
        battery_pct: Some(p),
        ..Default::default()
    }
    .normalized()
    .battery_pct
    .unwrap()
}

fn normalized_alarm(m: u32) -> u32 {
    DeviceStatus {
        next_alarm_min: Some(m),
        ..Default::default()
    }
    .normalized()
    .next_alarm_min
    .unwrap()
}

#[test]
fn device_status_normalization_keeps_exact_battery_and_caps_alarm() {
    let exact = [0, 2, 3, 63, 87, 98, 200].map(normalized_battery);
    assert_eq!(exact, [0, 2, 3, 63, 87, 98, 100]);
    assert_eq!(normalized_alarm(99_999), 1440);
}

#[test]
fn next_alarm_is_rounded_to_15_minutes_when_sent_and_parsed() {
    assert_eq!(
        [0, 7, 8, 22, 23, 1440, 99_999].map(normalized_alarm),
        [0, 0, 15, 15, 30, 1440, 1440]
    );
    let parsed = |m: u32| match parse_status(&format!(r#","next_alarm_min":{m}"#)) {
        Some(DataMessage::DeviceStatus(s)) => s.next_alarm_min,
        other => panic!("{other:?}"),
    };
    assert_eq!(parsed(7), Some(0));
    assert_eq!(parsed(37), Some(30));
    assert_eq!(parsed(1439), Some(1440));
}

#[test]
fn talk_status_fields_parse_and_encode_back() {
    let raw = r#"{"type":"device_status","v":3,"talk":"muted","talker":"other","noise_paused":true,"talk_retry_in_ms":12000,"talk_audible":"uncertain"}"#;
    let Some(DataMessage::DeviceStatus(s)) = parse(raw) else {
        panic!("status");
    };
    assert_eq!(s.talk, Some(TalkStatus::Muted));
    assert_eq!(s.talker, Some(Talker::Other));
    assert_eq!(s.noise_paused, Some(true));
    assert_eq!(s.talk_retry_in_ms, Some(12_000));
    assert_eq!(s.talk_audible, Some(TalkAudible::Uncertain));
    assert_eq!(encode_data_message(&DataMessage::DeviceStatus(s)), raw);
}

#[test]
fn unknown_talk_words_are_no_value_and_wrong_types_are_errors() {
    let Some(DataMessage::DeviceStatus(s)) =
        parse(r#"{"type":"device_status","v":3,"talk":"loud","talker":"nobody"}"#)
    else {
        panic!("status");
    };
    assert_eq!((s.talk, s.talker), (None, None));
    for raw in [
        r#"{"type":"device_status","v":3,"talk":1}"#,
        r#"{"type":"device_status","v":3,"noise_paused":"yes"}"#,
        r#"{"type":"device_status","v":3,"talk_retry_in_ms":-1}"#,
        r#"{"type":"device_status","v":3,"talk_retry_in_ms":3600001}"#,
        r#"{"type":"device_status","v":3,"talk_audible":false}"#,
    ] {
        assert_eq!(parse(raw), None, "{raw}");
    }
}

#[test]
fn unset_fields_stay_off_the_wire() {
    assert_eq!(
        encode_data_message(&DataMessage::DeviceStatus(DeviceStatus::default())),
        r#"{"type":"device_status","v":3}"#
    );
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn status_carries_leak_candidate_type_and_network_but_no_address() {
    let Some(DataMessage::DeviceStatus(s)) = parse_status(
        r#","send_leak_kbps":40,"local_candidate":"relay","network":"cellular","no_sound":true"#,
    ) else {
        panic!("status with the new fields did not parse");
    };
    assert_eq!(s.send_leak_kbps, Some(40));
    assert_eq!(s.local_candidate, Some(CandidateType::Relay));
    assert_eq!(s.network, Some(NetworkType::Cellular));
    assert_eq!(s.no_sound, Some(true));
    let wire = encode_data_message(&DataMessage::DeviceStatus(s.clone()));
    assert!(wire.contains(r#""local_candidate":"relay""#), "{wire}");
    assert!(wire.contains(r#""network":"cellular""#), "{wire}");
    assert!(wire.contains(r#""send_leak_kbps":40"#), "{wire}");
    assert_eq!(parse(&wire), Some(DataMessage::DeviceStatus(s)));
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn a_status_without_the_new_fields_still_parses_and_a_wrong_type_rejects_it() {
    assert!(parse_status("").is_some());
    assert!(parse_status(r#","send_leak_kbps":"fast""#).is_none());
    assert!(parse_status(r#","send_leak_kbps":-1"#).is_none());
    assert!(parse_status(r#","no_sound":"yes""#).is_none());
}

// spec: audio-monitoring/older-parent-app
#[test]
fn a_parent_ignores_status_fields_it_does_not_know() {
    // The relation of the other parent's gate is new; an older parent app must parse the rest.
    for extra in [
        r#","battery_pct":40,"other_parent_gate":"less_sensitive""#,
        r#","battery_pct":40,"other_parent_gate":"a_value_from_the_future""#,
    ] {
        assert!(parse_status(extra).is_some(), "{extra}");
    }
}
