//! The building blocks of a recipe: a note, a note with an overtone and a gap.

use super::model::{TonePartial, ToneSegment};

pub(super) fn note(main: TonePartial, ms: u32, fade_ms: u32) -> ToneSegment {
    ToneSegment {
        partials: vec![main],
        ms,
        fade_ms,
    }
}

/// A note with a quieter overtone.
pub(super) fn note_with_overtone(
    main: TonePartial,
    over: TonePartial,
    ms: u32,
    fade_ms: u32,
) -> ToneSegment {
    ToneSegment {
        partials: vec![main, over],
        ms,
        fade_ms,
    }
}

pub(super) fn gap(ms: u32) -> ToneSegment {
    ToneSegment {
        partials: Vec::new(),
        ms,
        fade_ms: 0,
    }
}
