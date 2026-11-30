//! The life of the noise pause one talk causes: its start, its tail and its end.

use super::TALK_NOISE_TAIL_MS;
use super::arbiter::{Pause, TalkArbiter, cooldown_ms};
use super::budget::Span;

impl TalkArbiter {
    /// A talk was accepted: the noise gate is paused from now on.
    pub fn begin_pause(&mut self, now: u64) {
        self.pause = Some(Pause {
            start: now,
            end_at: None,
        });
    }

    /// Playback ended (or the talk was abandoned): the gate stays paused for the tail.
    pub fn playback_ended(&mut self, now: u64) {
        if let Some(p) = self.pause.as_mut()
            && p.end_at.is_none()
        {
            p.end_at = Some(now.saturating_add(TALK_NOISE_TAIL_MS));
        }
    }

    /// The noise gate is paused (a talk runs or its tail has not passed).
    pub fn is_paused(&self) -> bool {
        self.pause.is_some()
    }

    /// A talk runs (a pause without a tail yet).
    pub fn talk_running(&self) -> bool {
        matches!(self.pause, Some(Pause { end_at: None, .. }))
    }

    /// Ends the pause when its tail has passed and starts the cooldown. `true` exactly once per
    /// pause: the caller restarts the gate's hold time and tells the parents.
    pub fn tick(&mut self, now: u64, hold_ms: u64) -> bool {
        let Some(Pause {
            start,
            end_at: Some(end),
        }) = self.pause
        else {
            return false;
        };
        if now < end {
            return false;
        }
        self.pause = None;
        self.budget.record(Span { start, end });
        self.cooldown_until = end.saturating_add(cooldown_ms(hold_ms));
        self.budget.prune(now);
        true
    }
}
