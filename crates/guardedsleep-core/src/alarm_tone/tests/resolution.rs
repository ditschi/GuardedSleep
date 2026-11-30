//! Ids and their resolution: a stored value never silences the alarm.

use crate::alarm_tone::{AlarmToneId, alarm_tones, resolve_alarm_tone};

#[test]
fn every_id_resolves_to_its_own_tone() {
    for id in AlarmToneId::ALL {
        assert_eq!(resolve_alarm_tone(id.as_str()).id, id.as_str());
    }
}

#[test]
fn unknown_values_resolve_to_classic() {
    let long = "x".repeat(1024);
    for bad in [
        "",
        "none",
        "Classic",
        " classic",
        "silent",
        "../x",
        long.as_str(),
    ] {
        assert_eq!(resolve_alarm_tone(bad).id, "classic", "{bad:?}");
    }
}

#[test]
fn ids_are_unique_stable_and_in_picker_order() {
    let ids: Vec<String> = alarm_tones().into_iter().map(|t| t.id).collect();
    assert_eq!(ids, ["classic", "low", "beacon", "rising", "chime"]);
}
