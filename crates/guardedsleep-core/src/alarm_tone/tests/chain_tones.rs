//! The two fixed tones of the not-connected chain: the urgent tone at 5 minutes and the positive
//! tone on connection (change `quiet-until-first-connection`, slice 1b).

use crate::alarm_tone::recipes::{connected_chime, urgent_tone};
use crate::alarm_tone::{ToneSegment, alarm_tones, resolve_alarm_tone};

fn peak(segments: &[ToneSegment]) -> f64 {
    segments.iter().map(ToneSegment::peak).fold(0.0, f64::max)
}

/// The pitch contour: the lowest partial of every sounding segment.
fn contour(segments: &[ToneSegment]) -> Vec<u32> {
    segments
        .iter()
        .filter(|s| !s.partials.is_empty())
        .map(|s| {
            s.partials
                .iter()
                .map(|p| p.freq_hz)
                .fold(f64::MAX, f64::min)
                .round() as u32
        })
        .collect()
}

/// The rhythm: the length of every segment, gaps included.
fn rhythm(segments: &[ToneSegment]) -> Vec<u32> {
    segments.iter().map(|s| s.ms).collect()
}

#[test]
fn the_urgent_tone_differs_from_every_soft_and_alarm_recipe_and_meets_the_loudness_floor() {
    // spec: connection-status/urgent-tone-and-prompt-at-5-minutes
    let urgent = urgent_tone();
    assert!(!urgent.is_empty(), "the urgent tone has a recipe");
    for t in alarm_tones() {
        for (what, other) in [("soft", &t.soft), ("alarm", &t.alarm)] {
            assert_ne!(contour(&urgent), contour(other), "{} {what}: pitch", t.id);
            assert_ne!(rhythm(&urgent), rhythm(other), "{} {what}: rhythm", t.id);
        }
    }
    // The same floor as the level 3 alarms: audible in a bedroom with the screen off.
    assert!(
        (0.70..=1.0).contains(&peak(&urgent)),
        "urgent peak {}",
        peak(&urgent)
    );
}

#[test]
fn the_positive_tone_is_three_rising_notes_under_a_second_at_half_the_soft_peak() {
    // spec: connection-status/positive-tone-on-connection
    let chime = connected_chime();
    let notes = contour(&chime);
    assert_eq!(notes.len(), 3, "exactly 3 notes: {notes:?}");
    assert!(notes.windows(2).all(|w| w[0] < w[1]), "rising: {notes:?}");
    let total: u32 = chime.iter().map(|s| s.ms).sum();
    assert!(total < 1_000, "{total} ms");
    // Half the peak of the default soft tone (the reference), within 10 %.
    let soft = peak(&resolve_alarm_tone("classic").soft);
    let want = soft * 0.5;
    assert!(
        (peak(&chime) - want).abs() <= want * 0.10,
        "chime peak {} vs {want}",
        peak(&chime)
    );
}

#[test]
fn the_urgent_tone_ignores_the_tone_pair() {
    // spec: connection-status/urgent-tone-ignores-the-tone-pair
    // A fixed recipe: there is no parameter, so every tone pair gets the same bytes. The urgent
    // tone is also never an entry of the picker.
    assert_eq!(urgent_tone(), urgent_tone());
    assert!(!urgent_tone().is_empty());
    for t in alarm_tones() {
        assert_ne!(urgent_tone(), t.alarm, "{}", t.id);
        assert_ne!(urgent_tone(), t.soft, "{}", t.id);
    }
}
