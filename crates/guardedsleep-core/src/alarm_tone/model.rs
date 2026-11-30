//! What a tone is made of: sine partials in segments.

use serde::{Deserialize, Serialize};

/// One sine component of a segment.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct TonePartial {
    pub freq_hz: f64,
    /// Linear amplitude, 0..1 of full scale. The peak of a segment is the sum of its partials.
    pub amplitude: f64,
}

impl TonePartial {
    pub(super) fn sine(freq_hz: f64, amplitude: f64) -> Self {
        Self { freq_hz, amplitude }
    }
}

/// A stretch of sound, or of silence when `partials` is empty.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct ToneSegment {
    pub partials: Vec<TonePartial>,
    pub ms: u32,
    /// Fade in and fade out, so a tone never clicks.
    pub fade_ms: u32,
}

impl ToneSegment {
    /// Sum of the partial amplitudes; 0 for a gap.
    pub fn peak(&self) -> f64 {
        self.partials.iter().map(|p| p.amplitude).sum()
    }
}

/// A tone: a soft reminder (level 2, every 10 s, and a baby device stopped on purpose) and one
/// cycle of the looping alarm (level 3). The alarm cycle includes its trailing pause.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct AlarmTone {
    /// One of the stable ids (`AlarmToneId::as_str`).
    pub id: String,
    pub soft: Vec<ToneSegment>,
    pub alarm: Vec<ToneSegment>,
}

impl AlarmTone {
    /// Total length of the segments in ms.
    pub fn soft_ms(&self) -> u32 {
        self.soft.iter().map(|s| s.ms).sum()
    }

    /// Length of one alarm cycle in ms.
    pub fn alarm_cycle_ms(&self) -> u32 {
        self.alarm.iter().map(|s| s.ms).sum()
    }
}
