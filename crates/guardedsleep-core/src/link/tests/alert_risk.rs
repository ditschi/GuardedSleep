//! The risky-setting rule of the alert settings (`rework-noise-alerting`, design D6). The core
//! only answers "is this setting risky"; showing the warning once per setting and storing the
//! acknowledgement belong to the platform.

use crate::link::*;

const NOW: ChannelPlan = ChannelPlan {
    on: true,
    delay_ms: 0,
};
const OFF: ChannelPlan = ChannelPlan {
    on: false,
    delay_ms: 0,
};
const AFTER_30: ChannelPlan = ChannelPlan {
    on: true,
    delay_ms: 30_000,
};

#[test]
// spec: parent-alerts/vibrate-only-warns
fn vibrate_only_and_screen_only_are_risky() {
    assert!(AlertPreset::VibrateOnly.setting().risks());
    assert!(AlertPreset::ScreenOnly.setting().risks());
}

#[test]
// spec: parent-alerts/custom-with-sound-off-warns
fn a_custom_setting_with_sound_off_is_risky_whatever_vibration_does() {
    for vibration in [NOW, OFF] {
        let setting = AlertSetting::custom(vibration, OFF).expect("valid");
        assert!(setting.risks(), "{vibration:?}");
    }
}

#[test]
// spec: parent-alerts/warning-not-repeated-at-the-start-failure
fn the_risk_is_a_pure_function_of_the_setting_so_the_platform_can_remember_the_warning() {
    // Core part only: the answer does not depend on history or on how often it is asked. The
    // "shown once per setting" storage and "no dialog at the start" are platform (D6).
    let setting = AlertPreset::ScreenOnly.setting();
    assert_eq!(setting.risks(), setting.risks());
    assert!(setting.risks());
    assert_eq!(AlertSetting::custom(OFF, OFF), Ok(setting));
}

#[test]
// spec: parent-alerts/sound-on-shows-nothing
fn every_setting_with_sound_on_is_not_risky() {
    for preset in [
        AlertPreset::SoundAndVibration,
        AlertPreset::VibrateFirst,
        AlertPreset::ScreenAndSound,
    ] {
        assert!(!preset.setting().risks(), "{preset:?}");
    }
    for (vibration, sound) in [(NOW, NOW), (OFF, NOW), (AFTER_30, NOW), (NOW, AFTER_30)] {
        let setting = AlertSetting::custom(vibration, sound).expect("valid");
        assert!(!setting.risks(), "{setting:?}");
    }
}
