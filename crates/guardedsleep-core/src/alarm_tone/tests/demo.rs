//! The preview and the test of the tone picker.

use crate::alarm_tone::{AlarmToneDemo, AlarmToneDemoKind, alarm_tone_demo, alarm_tones};

fn total_ms(d: &AlarmToneDemo) -> u32 {
    d.segments.iter().map(|s| s.ms).sum()
}

#[test]
fn preview_is_soft_pause_and_two_cycles_at_half_gain() {
    for tone in alarm_tones() {
        let d = alarm_tone_demo(&tone.id, AlarmToneDemoKind::Preview);
        assert_eq!(d.id, tone.id);
        assert_eq!(d.gain, 0.5);
        assert_eq!(
            total_ms(&d),
            tone.soft_ms() + 300 + 2 * tone.alarm_cycle_ms()
        );
        assert_eq!(d.segments[..tone.soft.len()], tone.soft[..]);
        assert!(d.segments[tone.soft.len()].partials.is_empty());
        assert_eq!(d.segments[tone.soft.len()].ms, 300);
    }
}

#[test]
fn test_runs_about_eight_seconds_at_full_gain() {
    for tone in alarm_tones() {
        let d = alarm_tone_demo(&tone.id, AlarmToneDemoKind::Test);
        assert_eq!(d.gain, 1.0);
        let ms = total_ms(&d);
        // Whole cycles, reaching 8 s but not overshooting by a full cycle.
        assert!(ms >= 8_000, "{} {ms}", tone.id);
        assert!(ms < 8_000 + tone.alarm_cycle_ms(), "{} {ms}", tone.id);
        let cycles = (ms - tone.soft_ms() - 300) / tone.alarm_cycle_ms();
        // The formula the platforms used before: max(1, ceil((8000 - soft - 300) / cycle)).
        let lead = tone.soft_ms() + 300;
        let expected = (8_000 - lead).div_ceil(tone.alarm_cycle_ms()).max(1);
        assert_eq!(cycles, expected, "{}", tone.id);
    }
}

#[test]
fn an_unknown_id_demos_classic() {
    let d = alarm_tone_demo("silent", AlarmToneDemoKind::Preview);
    assert_eq!(d.id, "classic");
    assert!(!d.segments.is_empty());
}
