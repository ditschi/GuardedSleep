//! Connection alarm tones of the parent device (`parent-alerts` "Connection alarm tone").
//!
//! Pure data: each tone is a recipe of sine segments that the platforms synthesize and play
//! (Android `PcmSynth`, web `AlertPlayer`). Recipes and the id resolution live here so both
//! platforms sound the same and the "never silent" rule is stated and tested once: there is no
//! silent id, and any unknown stored value resolves to the default tone.

mod demo;
mod id;
mod model;
mod recipes;
mod segments;

#[cfg(test)]
mod tests;

pub use demo::{
    AlarmToneDemo, AlarmToneDemoKind, DEMO_PAUSE_MS, PREVIEW_CYCLES, PREVIEW_GAIN, TEST_MS,
    alarm_tone_demo,
};
pub use id::AlarmToneId;
pub use model::{AlarmTone, TonePartial, ToneSegment};
pub use recipes::{alarm_tones, resolve_alarm_tone};
