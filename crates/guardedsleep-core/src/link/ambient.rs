//! The start step of an alert from one short measurement of the parent's surroundings
//! (`adapt-alert-volume-to-surroundings`). Pure: frames in, a step out. The level and the band
//! are held in memory only until the alert starts and are never printed (hand-written `Debug`).

// aihealth: disable=primitive_obsession -- the measurement is RMS frames, a core clock reading and volume step counts; a newtype per number would only rename them

use std::fmt;

use serde::{Deserialize, Serialize};

use super::constants::VOLUME_STEPS;
use super::state::Link;

/// The platform measures this long (it ignores any other window).
pub(super) const MEASURE_WINDOW_MS: u64 = 1_000;
/// The longest the sound waits for the answer, counted from the request.
pub(super) const ANSWER_LIMIT_MS: u64 = 1_500;
/// The least time between two requests, whatever the event.
pub(super) const REQUEST_GAP_MS: u64 = 60_000;

/// How long after the local user's request a test event still counts as theirs.
pub(super) const LOCAL_TEST_WINDOW_MS: u64 = 10_000;

/// Frames below this are the digital silence of a blocked capture.
const SILENT_BELOW: f64 = 1e-6;
const MIN_FRAMES: usize = 5;
const MAX_FRAMES: usize = 100;
/// Upper edges of the offsets 0, 1 and 2; louder surroundings give offset 3.
const BAND_EDGES: [f64; 3] = [0.01, 0.05, 0.15];

/// The ambient level in words, for the test alert sheet (`quiet`, `normal`, `loud`, `very loud`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Band {
    Quiet,
    Normal,
    Loud,
    VeryLoud,
}

impl fmt::Debug for Band {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Band(<redacted>)")
    }
}

/// What the test alert sheet says about the start volume: the band in words, that the volume is
/// fixed (setting off, no permission, headphones or the 60 s limiter) or that the capture is not
/// working. The one place a band leaves the core, for the sheet only; `Debug` hides it (and the
/// event that carries it is never logged, `parent-alerts` "The measurer holds nothing").
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum StartVolumeWord {
    Fixed,
    NotWorking,
    Quiet,
    Normal,
    Loud,
    VeryLoud,
}

impl fmt::Debug for StartVolumeWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StartVolumeWord(<redacted>)")
    }
}

impl StartVolumeWord {
    /// The word of a decided start: a band, or a capture that gave none.
    pub(super) fn of(step: StartStep) -> StartVolumeWord {
        match step.band {
            Some(Band::Quiet) => StartVolumeWord::Quiet,
            Some(Band::Normal) => StartVolumeWord::Normal,
            Some(Band::Loud) => StartVolumeWord::Loud,
            Some(Band::VeryLoud) => StartVolumeWord::VeryLoud,
            None => StartVolumeWord::NotWorking,
        }
    }
}

/// Where the audio starts, and the band when a measurement decided it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct StartStep {
    pub(super) step: u8,
    pub(super) band: Option<Band>,
}

impl fmt::Debug for StartStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StartStep(<redacted>)")
    }
}

/// The start step for the measured `frames`. Without a usable measurement it is `fixed` (at most
/// the highest step). A usable one gives the minimum step plus the offset of the band, never
/// above the highest step minus one, so the alert always has a step left to rise.
pub(super) fn start_step(frames: &[f64], fixed: u8, steps: u8) -> StartStep {
    let highest = steps.saturating_sub(1);
    let Some(level) = ambient_level(frames) else {
        return StartStep {
            step: fixed.min(highest),
            band: None,
        };
    };
    let band = band_of(level);
    StartStep {
        step: (band as u8).min(highest.saturating_sub(1)),
        band: Some(band),
    }
}

fn band_of(level: f64) -> Band {
    match BAND_EDGES.iter().position(|edge| level < *edge) {
        Some(0) => Band::Quiet,
        Some(1) => Band::Normal,
        Some(_) => Band::Loud,
        None => Band::VeryLoud,
    }
}

/// The 20th percentile of the frames by nearest rank (`ceil(0.2 * n) - 1`, the second lowest of
/// ten), so one bang does not count. `None` for frames that cannot come from a live microphone:
/// fewer than 5 or more than 100, a value that is not between 0.0 and 1.0, all below 1e-6 or all
/// equal.
fn ambient_level(frames: &[f64]) -> Option<f64> {
    let n = frames.len();
    if !(MIN_FRAMES..=MAX_FRAMES).contains(&n) || !frames.iter().all(|v| (0.0..=1.0).contains(v)) {
        return None;
    }
    let mut sorted = frames.to_vec();
    sorted.sort_by(f64::total_cmp);
    let (lowest, highest) = (sorted.first().copied()?, sorted.last().copied()?);
    if highest < SILENT_BELOW || lowest == highest {
        return None;
    }
    sorted.get(n.div_ceil(5) - 1).copied()
}

/// Where one noise event stands with its measurement. It lives in the event, so the value is
/// gone when the event ends and the next alert asks again.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    /// Nothing asked yet.
    #[default]
    Idle,
    /// Asked at this core time; the sound waits for the answer.
    Waiting { asked_at: u64 },
    /// Decided: the audio starts here.
    Answered(StartStep),
}

/// The parent's settings for the start step and the time of the last request.
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct Policy {
    pub(super) adapt: bool,
    pub(super) fixed: u8,
    pub(super) mic_allowed: bool,
    /// Headphones or Bluetooth are the output (default: the speaker).
    pub(super) off_speaker: bool,
    pub(super) last_request: Option<u64>,
    /// When the local user asked for a test alert; the next test event within
    /// [`LOCAL_TEST_WINDOW_MS`] is that test, any other test event came from outside.
    pub(super) local_test_asked: Option<u64>,
}

impl Policy {
    /// Takes the local test request: true if a test event arriving `now` is the local user's.
    pub(super) fn take_local_test(&mut self, now: u64) -> bool {
        self.local_test_asked
            .take()
            .is_some_and(|at| now.saturating_sub(at) <= LOCAL_TEST_WINDOW_MS)
    }

    /// May a request go out now? Off, no permission or the 60 s limiter says no.
    pub(super) fn may_ask(&self, now: u64) -> bool {
        self.adapt
            && self.mic_allowed
            && !self.off_speaker
            && self
                .last_request
                .is_none_or(|at| now.saturating_sub(at) >= REQUEST_GAP_MS)
    }
}

impl Link {
    /// The answer to `measure_ambient`. Too late or unusable frames give the fixed step. Only a
    /// waiting event takes an answer; anything else is ignored.
    pub(super) fn on_ambient_answer(&mut self, frames: Option<&[f64]>) {
        let (now, fixed) = (self.now, self.watch.ambient.fixed);
        let Some(e) = self.watch.event.as_mut() else {
            return;
        };
        let Phase::Waiting { asked_at } = e.alert.ambient else {
            return;
        };
        let late = now.saturating_sub(asked_at) >= ANSWER_LIMIT_MS;
        let step = match frames {
            Some(f) if !late => start_step(f, fixed, VOLUME_STEPS),
            _ => start_step(&[], fixed, VOLUME_STEPS),
        };
        e.alert.ambient = Phase::Answered(step);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_level(level: f64) -> Vec<f64> {
        let mut frames = vec![level * 0.5, level];
        frames.extend(std::iter::repeat_n(level * 1.5, 8));
        frames
    }

    #[test]
    fn debug_hides_the_band_the_word_and_the_step() {
        let step = start_step(&with_level(0.08), 0, 5);
        assert_eq!(format!("{step:?}"), "StartStep(<redacted>)");
        assert_eq!(format!("{:?}", Band::Loud), "Band(<redacted>)");
        assert_eq!(
            format!("{:?}", StartVolumeWord::of(step)),
            "StartVolumeWord(<redacted>)"
        );
    }

    #[test]
    fn a_highest_frame_at_the_silent_limit_is_not_silent() {
        let band = |highest: f64| {
            let mut frames = vec![0.0; 9];
            frames.push(highest);
            start_step(&frames, 3, 5).band.is_some()
        };
        assert!(!band(SILENT_BELOW / 2.0), "below the limit");
        assert!(band(SILENT_BELOW), "at the limit");
        assert!(band(SILENT_BELOW * 2.0), "above the limit");
    }

    #[test]
    fn the_bands_give_their_offsets_at_the_edges() {
        let steps = 5;
        let got: Vec<u8> = [0.0099, 0.01, 0.0499, 0.05, 0.1499, 0.15]
            .iter()
            .map(|l| start_step(&with_level(*l), 0, steps).step)
            .collect();
        assert_eq!(got, vec![0, 1, 1, 2, 2, 3]);
    }

    #[test]
    fn the_start_stays_below_the_highest_step() {
        // Highest step 2: a level of 0.5 starts at step 1.
        assert_eq!(start_step(&with_level(0.5), 0, 3).step, 1);
        assert_eq!(start_step(&with_level(0.5), 0, 5).step, 3);
        assert_eq!(start_step(&with_level(0.5), 0, 1).step, 0);
    }

    #[test]
    fn one_bang_does_not_count() {
        let mut frames = vec![0.002; 9];
        frames[0] = 0.0015;
        frames.push(0.9);
        let got = start_step(&frames, 0, 5);
        assert_eq!((got.step, got.band), (0, Some(Band::Quiet)));
    }

    #[test]
    fn the_percentile_is_nearest_rank() {
        // Ten frames: the second lowest; five frames: the lowest.
        let ten: Vec<f64> = (1..=10).map(|i| f64::from(i) * 0.001).collect();
        assert_eq!(ambient_level(&ten), Some(0.002));
        assert_eq!(ambient_level(&ten[..5]), Some(0.001));
        assert_eq!(ambient_level(&ten[..6]), Some(0.002));
    }

    #[test]
    fn a_quiet_room_is_not_silence() {
        let mut frames = vec![1e-6; 9];
        frames.push(2e-6);
        assert_eq!(ambient_level(&frames), Some(1e-6));
    }

    #[test]
    fn silent_constant_and_invalid_frames_fall_back_to_the_fixed_step() {
        let alternating: Vec<f64> = (0..10)
            .map(|i| if i % 2 == 0 { 0.0 } else { 1e-7 })
            .collect();
        let cases: Vec<Vec<f64>> = vec![
            vec![0.0; 10],
            vec![1e-7; 10],
            alternating,
            vec![0.01; 10],
            vec![0.01, 0.02, 0.03, 0.04],
            vec![0.01; 101],
            [vec![0.01; 9], vec![f64::NAN]].concat(),
            [vec![0.01; 9], vec![-0.001]].concat(),
            [vec![0.01; 9], vec![1.0001]].concat(),
            [vec![0.01; 9], vec![f64::INFINITY]].concat(),
        ];
        for frames in cases {
            let got = start_step(&frames, 2, 5);
            assert_eq!((got.step, got.band), (2, None), "{frames:?}");
        }
    }

    #[test]
    fn the_edges_of_the_valid_range_count() {
        assert!(ambient_level(&[0.0, 1.0, 0.5, 0.5, 0.5]).is_some());
        assert_eq!(ambient_level(&vec![0.01; 100]), None);
        let mut hundred = vec![0.01; 100];
        hundred[0] = 0.02;
        assert!(ambient_level(&hundred).is_some());
    }

    #[test]
    fn the_fixed_step_is_at_most_the_highest_step() {
        assert_eq!(start_step(&[], 9, 5).step, 4);
    }

    #[test]
    fn nothing_prints_the_values() {
        let got = start_step(&with_level(0.123456), 0, 5);
        let shown = format!("{got:?} {:?}", got.band);
        assert!(!shown.chars().any(|c| c.is_ascii_digit()), "{shown}");
    }
}
