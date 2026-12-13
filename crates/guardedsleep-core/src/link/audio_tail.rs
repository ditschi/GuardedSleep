//! The audio tail: the microphone path stays open after the last loud sample of a noise event that
//! passed the hold (`noise-hold-and-audio-tail`). One small record, kept next to the gate state so
//! it can later move into a per-link record.

use super::constants::AUDIO_TAIL_CAP_MS;
use crate::noise::RELEASE_MS;
use crate::time::{DurationMs, MonoMs};

/// The tail setting and the two clocks it runs on.
#[derive(Debug, Clone, Copy)]
pub(super) struct AudioTail {
    length: DurationMs,
    /// The last loud sample of a noise event that passed the hold.
    loud_at: Option<MonoMs>,
    /// When the gate of that event turned quiet; `None` while it is loud.
    quiet_at: Option<MonoMs>,
}

impl AudioTail {
    pub(super) fn new(length: DurationMs) -> Self {
        Self {
            length,
            loud_at: None,
            quiet_at: None,
        }
    }

    /// Whether the tail keeps the microphone path open at `now`: the last loud sample plus the
    /// longer of the tail and the gate's release has not passed, and the gate has been quiet for
    /// less than [`AUDIO_TAIL_CAP_MS`]. A sound that never passed the hold has no loud sample, so
    /// it has no tail.
    pub(super) fn is_open(&self, now: MonoMs) -> bool {
        let Some(loud_at) = self.loud_at else {
            return false;
        };
        let end = loud_at.after(self.length.max(DurationMs::new(RELEASE_MS)));
        now < end && !self.is_capped(now)
    }

    fn is_capped(&self, now: MonoMs) -> bool {
        let cap = DurationMs::new(AUDIO_TAIL_CAP_MS);
        self.quiet_at.is_some_and(|quiet| now >= quiet.after(cap))
    }

    /// The gate turned loud: a new event starts a fresh tail.
    pub(super) fn gate_loud(&mut self, now: MonoMs) {
        self.loud_at = Some(now);
        self.quiet_at = None;
    }

    /// The gate turned quiet: the cap runs from here.
    pub(super) fn gate_quiet(&mut self, now: MonoMs) {
        self.quiet_at = Some(now);
    }

    /// A loud sample restarts a tail that is running.
    pub(super) fn restart(&mut self, now: MonoMs) {
        self.loud_at = Some(now);
    }

    /// Change the setting. A change alone never opens the audio: an ended tail stays ended under
    /// a longer setting.
    pub(super) fn set_length(&mut self, now: MonoMs, length: DurationMs) {
        if !self.is_open(now) {
            self.loud_at = None;
        }
        self.length = length;
    }
}
