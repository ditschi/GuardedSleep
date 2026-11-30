//! The recipes: the limits of the design and the snapshot of the whole table.

use crate::alarm_tone::segments::{gap, note};
use crate::alarm_tone::{TonePartial, ToneSegment, alarm_tones, resolve_alarm_tone};

#[test]
fn soft_tones_are_gentle_and_short() {
    for t in alarm_tones() {
        let peak = t.soft.iter().map(ToneSegment::peak).fold(0.0, f64::max);
        assert!(
            peak > 0.0 && peak <= 0.40 + 1e-9,
            "{} soft peak {peak}",
            t.id
        );
        assert!(t.soft_ms() <= 800, "{} soft {} ms", t.id, t.soft_ms());
    }
}

#[test]
fn alarms_are_loud_with_a_short_cycle_that_mostly_sounds() {
    for t in alarm_tones() {
        let peak = t.alarm.iter().map(ToneSegment::peak).fold(0.0, f64::max);
        assert!((0.70..=1.0).contains(&peak), "{} alarm peak {peak}", t.id);
        let cycle = t.alarm_cycle_ms();
        assert!((800..=1600).contains(&cycle), "{} cycle {cycle} ms", t.id);
        let sounding: u32 = t
            .alarm
            .iter()
            .filter(|s| !s.partials.is_empty())
            .map(|s| s.ms)
            .sum();
        assert!(
            sounding * 100 >= cycle * 40,
            "{} sounds {sounding}/{cycle}",
            t.id
        );
    }
}

#[test]
fn frequencies_stay_in_the_audible_band() {
    for t in alarm_tones() {
        for s in t.soft.iter().chain(&t.alarm) {
            assert!(
                s.fade_ms * 2 <= s.ms.max(1),
                "{} fade longer than segment",
                t.id
            );
            for p in &s.partials {
                assert!(
                    (400.0..=1200.0).contains(&p.freq_hz),
                    "{} {} Hz",
                    t.id,
                    p.freq_hz
                );
                assert!(p.amplitude > 0.0 && p.amplitude <= 1.0);
            }
        }
    }
}

#[test]
fn classic_is_todays_tone() {
    let t = resolve_alarm_tone("classic");
    let partial = TonePartial {
        freq_hz: 660.0,
        amplitude: 0.35,
    };
    assert_eq!(t.soft, vec![note(partial, 450, 80)]);
    assert_eq!(t.alarm_cycle_ms(), 1200);
    assert_eq!(t.alarm[0].partials[0].freq_hz, 880.0);
    assert_eq!(t.alarm[2].partials[0].freq_hz, 660.0);
}

#[test]
fn gaps_have_no_partials_and_every_tone_has_a_gap_in_its_alarm() {
    assert!(gap(10).partials.is_empty());
    for t in alarm_tones() {
        assert!(t.alarm.iter().any(|s| s.partials.is_empty()), "{}", t.id);
    }
}

#[test]
fn table_snapshot() {
    let json = serde_json::to_string_pretty(&alarm_tones()).expect("serializable");
    insta::assert_snapshot!(json);
}
