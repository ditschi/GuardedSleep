//! The silence value the parent sees, per scenario of `audio-monitoring` (decision 15): the
//! mapping lives once in the core, every client calls it.

use guardedsleep_core::protocol::{
    DeviceStatus, Dnd, Ringer, SilenceStatus, is_web_client, silence_status,
};

fn status(
    ringer: Option<Ringer>,
    dnd: Option<Dnd>,
    access: Option<bool>,
    quiet: Option<bool>,
) -> DeviceStatus {
    DeviceStatus {
        ringer,
        dnd,
        dnd_access: access,
        quiet_active: quiet,
        ..Default::default()
    }
}

fn silence(s: &DeviceStatus) -> SilenceStatus {
    silence_status(Some(s))
}

// spec: audio-monitoring/baby-phone-on-vibrate
#[test]
fn baby_phone_on_vibrate() {
    let s = status(
        Some(Ringer::Vibrate),
        Some(Dnd::Off),
        Some(true),
        Some(false),
    );
    assert_eq!(silence(&s), SilenceStatus::MayBuzz);
}

// spec: audio-monitoring/baby-phone-rings
#[test]
fn baby_phone_rings() {
    let s = status(Some(Ringer::Normal), Some(Dnd::Off), Some(true), None);
    assert_eq!(silence(&s), SilenceStatus::MayRing);
}

// spec: audio-monitoring/silent-ringer-without-the-rule
#[test]
fn silent_ringer_without_the_rule() {
    let s = status(Some(Ringer::Silent), Some(Dnd::Off), None, Some(false));
    assert_eq!(silence(&s), SilenceStatus::ScreenMayLight);
    // No noise to fix, so missing access does not change it.
    let s = status(
        Some(Ringer::Silent),
        Some(Dnd::Off),
        Some(false),
        Some(false),
    );
    assert_eq!(silence(&s), SilenceStatus::ScreenMayLight);
}

// spec: audio-monitoring/own-rule-active
#[test]
fn own_rule_active() {
    let s = status(
        Some(Ringer::Normal),
        Some(Dnd::AlarmsOnly),
        Some(true),
        Some(true),
    );
    assert_eq!(silence(&s), SilenceStatus::Silent);
}

// spec: audio-monitoring/user-s-own-do-not-disturb
#[test]
fn users_own_do_not_disturb() {
    for dnd in [Dnd::AlarmsOnly, Dnd::Total] {
        for ringer in [Ringer::Normal, Ringer::Vibrate, Ringer::Silent] {
            let s = status(Some(ringer), Some(dnd), Some(true), Some(false));
            assert_eq!(
                silence(&s),
                SilenceStatus::ScreenMayLight,
                "{ringer:?} {dnd:?}"
            );
        }
    }
    // A blocking Do Not Disturb without access still promises no noise.
    let s = status(Some(Ringer::Normal), Some(Dnd::Total), Some(false), None);
    assert_eq!(silence(&s), SilenceStatus::ScreenMayLight);
    // Priority-only follows the ringer.
    let s = status(Some(Ringer::Vibrate), Some(Dnd::Priority), Some(true), None);
    assert_eq!(silence(&s), SilenceStatus::MayBuzz);
}

// spec: audio-monitoring/no-do-not-disturb-access
#[test]
fn no_do_not_disturb_access() {
    for ringer in [Ringer::Normal, Ringer::Vibrate] {
        let s = status(Some(ringer), Some(Dnd::Off), Some(false), None);
        assert_eq!(silence(&s), SilenceStatus::NoAccess, "{ringer:?}");
    }
}

// spec: audio-monitoring/web-baby
#[test]
fn web_baby() {
    let s = status(None, None, None, None);
    assert_eq!(silence(&s), SilenceStatus::Unknown);
    assert!(is_web_client(&s));
    // Any one of the three present is a native baby.
    assert!(!is_web_client(&status(
        Some(Ringer::Unknown),
        None,
        None,
        None
    )));
    assert!(!is_web_client(&status(None, Some(Dnd::Off), None, None)));
    assert!(!is_web_client(&status(None, None, Some(true), None)));
    // The ringer unknown with access present reads as unknown, not as a web client.
    let s = status(Some(Ringer::Unknown), None, Some(true), None);
    assert_eq!(silence(&s), SilenceStatus::Unknown);
    assert!(!is_web_client(&s));
}

// spec: audio-monitoring/no-status-yet
#[test]
fn no_status_yet() {
    assert_eq!(silence_status(None), SilenceStatus::Unknown);
}
