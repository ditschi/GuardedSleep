//! The test alert names the start volume (`parent-alerts` "Test alert names the start volume",
//! "Local user only for the test alert measurement"): the measurement starts only after the local
//! user's request, and the outcome is one word for the sheet.

use super::ambient_scene::{Scene, live};
use crate::link::ambient::{Band, StartStep};
use crate::link::*;

#[test]
// spec: parent-alerts/test-shows-the-start-volume
fn the_test_names_the_start_volume_it_measured() {
    let mut s = Scene::adapting();
    s.request_test(1_000);
    s.probe_alert(1_500);
    assert_eq!(s.requests().len(), 1, "one measurement: {:?}", s.requests());
    s.answer(1_800, live(0.08));
    s.run_to(3_000);
    assert_eq!(s.tested(), vec![StartVolumeWord::Loud]);
}

#[test]
// spec: parent-alerts/test-shows-capture-not-working-failure
fn a_silent_capture_is_not_working_and_never_quiet() {
    let mut s = Scene::adapting();
    s.request_test(1_000);
    s.probe_alert(1_500);
    s.answer(1_800, vec![1e-7; 10]);
    s.run_to(3_000);
    assert_eq!(s.tested(), vec![StartVolumeWord::NotWorking]);
}

#[test]
// spec: parent-alerts/test-shows-capture-not-working-failure
fn no_answer_in_time_is_not_working() {
    let mut s = Scene::adapting();
    s.request_test(1_000);
    s.probe_alert(1_500);
    s.run_to(4_000);
    assert_eq!(s.tested(), vec![StartVolumeWord::NotWorking]);
}

#[test]
// spec: parent-alerts/test-with-the-setting-off
fn with_the_setting_off_the_test_says_the_start_volume_is_fixed() {
    let mut s = Scene::plain();
    s.request_test(1_000);
    s.probe_alert(1_500);
    s.run_to(3_000);
    assert!(s.requests().is_empty());
    assert_eq!(s.tested(), vec![StartVolumeWord::Fixed]);
}

#[test]
// spec: parent-alerts/test-alert-from-outside-failure
fn a_test_from_the_baby_unit_never_measures_and_names_nothing() {
    let mut s = Scene::adapting();
    s.probe_alert(1_500);
    s.run_to(4_000);
    assert!(s.requests().is_empty(), "{:?}", s.requests());
    assert!(s.tested().is_empty());
}

#[test]
// spec: parent-alerts/one-request-per-event
// spec: parent-alerts/test-alert-counts-against-the-limit
fn a_second_test_within_a_minute_does_not_measure_again() {
    let mut s = Scene::adapting();
    s.request_test(1_000);
    s.probe_alert(1_500);
    s.answer(1_800, live(0.02));
    s.request_test(5_000);
    s.probe_alert(5_500);
    s.run_to(8_000);
    assert_eq!(s.requests().len(), 1, "{:?}", s.requests());
    assert_eq!(
        s.tested(),
        vec![StartVolumeWord::Normal, StartVolumeWord::Fixed]
    );
}

#[test]
// spec: parent-alerts/test-shows-the-start-volume
fn the_word_is_never_printed() {
    assert_eq!(
        format!("{:?}", StartVolumeWord::Loud),
        "StartVolumeWord(<redacted>)"
    );
}

#[test]
// spec: parent-alerts/measurer-holds-ten-values
fn band_and_start_step_debug_name_no_level_band_or_step() {
    for band in [Band::Quiet, Band::Normal, Band::Loud, Band::VeryLoud] {
        let text = format!("{band:?}");
        for name in ["Quiet", "Normal", "Loud", "VeryLoud"] {
            assert!(!text.contains(name), "{text}");
        }
        let step = StartStep {
            step: 3,
            band: Some(band),
        };
        let text = format!("{step:?}");
        assert!(!text.contains('3') && !text.contains("step") && !text.contains("band"));
        for name in ["Quiet", "Normal", "Loud"] {
            assert!(!text.contains(name), "{text}");
        }
    }
}
