//! Connection alarm tones of the parent device (`parent-alerts` "Connection alarm tone").
//!
//! Pure data: each tone is a recipe of sine segments that the platforms synthesize and play
//! (Android `PcmSynth`, web `AlertPlayer`). Recipes and the id resolution live here so both
//! platforms sound the same and the "never silent" rule is stated and tested once: there is no
//! silent id, and any unknown stored value resolves to the default tone.

// Ids and samples arrive from the platform: return errors instead of panicking (AGENTS.md §5.3).
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use serde::{Deserialize, Serialize};

mod demo;
mod id;
mod model;
mod recipes;
mod segments;

#[cfg(test)]
mod tests;

pub use demo::{DEMO_PAUSE_MS, PREVIEW_CYCLES, PREVIEW_GAIN, TEST_MS, alarm_tone_demo};
pub use id::AlarmToneId;
pub use model::{TonePartial, ToneSegment};
pub use recipes::{alarm_tones, connected_chime, resolve_alarm_tone, urgent_tone};

// The three types below live here, not in submodules, so they keep their paths in the API
// snapshots of the bindings.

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

/// Which sequence the tone picker plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum AlarmToneDemoKind {
    /// Soft tone, then two alarm cycles, at reduced volume.
    Preview,
    /// Soft tone, then the alarm for about 8 seconds, at full volume.
    Test,
}

/// What the picker plays: segments one after another, each partial scaled by `gain`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct AlarmToneDemo {
    /// The resolved tone id.
    pub id: String,
    pub segments: Vec<ToneSegment>,
    pub gain: f64,
}
