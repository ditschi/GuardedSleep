//! The baby's arbitration of talks: one talker, the rate, the cooldown, the budget and the noise
//! pause.

use super::budget::{Budget, PAUSE_OVERHEAD_MS, Span};
use super::{TALK_BUDGET_MS, TALK_COOLDOWN_MIN_MS, TALK_MAX_MS, TALK_MIN_GRANT_MS};
use crate::protocol::TalkDenyReason;

/// The pause of the noise gate that one talk causes, and what limits how often it may happen.
///
/// A pause starts when the baby accepts a request (the chime), ends [`TALK_NOISE_TAIL_MS`] after
/// playback ended or the talk was abandoned, and is followed by a cooldown. A talk released before
/// its grant is a short pause like any other and counts toward the budget.
#[derive(Debug, Clone, Default)]
pub struct TalkArbiter {
    /// The last request, for the per-link rate limit.
    pub(super) last_request: Option<u64>,
    /// The running pause.
    pub(super) pause: Option<Pause>,
    /// The finished pauses of the budget window.
    pub(super) budget: Budget,
    /// New talks are denied until then (set when a pause ends).
    pub(super) cooldown_until: u64,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Pause {
    pub(super) start: u64,
    /// `None` while the talk runs; the end of the tail once playback ended.
    pub(super) end_at: Option<u64>,
}

/// `max(10 s, hold + 1 s)`: how long the gate must have run unpaused before the next talk.
pub fn cooldown_ms(hold_ms: u64) -> u64 {
    TALK_COOLDOWN_MIN_MS.max(hold_ms.saturating_add(1_000))
}

impl TalkArbiter {
    /// One talker, then the cooldown, then the budget. `Ok(max_ms)` means the request may start a
    /// pause, and the talk may last `max_ms` at most: [`TALK_MAX_MS`], or less when that would
    /// take the pauses of the window over [`TALK_BUDGET_MS`] (chime and tail included). With less
    /// than [`TALK_MIN_GRANT_MS`] left the request is denied as `budget`.
    pub fn admit(&mut self, now: u64, hold_ms: u64) -> Result<u64, TalkDenyReason> {
        self.budget.prune(now);
        if let Some(reason) = self.pause_denial(now, hold_ms) {
            return Err(reason);
        }
        if now < self.cooldown_until {
            return Err(TalkDenyReason::Cooldown {
                retry_in_ms: self.cooldown_until - now,
            });
        }
        let used = self.used_ms(now);
        let left = TALK_BUDGET_MS
            .saturating_sub(used)
            .saturating_sub(PAUSE_OVERHEAD_MS);
        if left < TALK_MIN_GRANT_MS {
            return Err(TalkDenyReason::Budget {
                retry_in_ms: self.budget.retry_ms(now, used),
            });
        }
        Ok(left.min(TALK_MAX_MS))
    }

    /// Why a running pause denies a request: a running talk is busy; the speaker's tail still
    /// counts as the pause, and the cooldown starts when it ends.
    fn pause_denial(&self, now: u64, hold_ms: u64) -> Option<TalkDenyReason> {
        match self.pause? {
            Pause { end_at: None, .. } => Some(TalkDenyReason::Busy),
            Pause {
                end_at: Some(end), ..
            } => Some(TalkDenyReason::Cooldown {
                retry_in_ms: end.saturating_sub(now).saturating_add(cooldown_ms(hold_ms)),
            }),
        }
    }

    /// Why a request would not pass right now, ignoring the rate and a running talk: the status the
    /// baby shows (`talk_retry_in_ms`).
    pub fn blocked(&self, now: u64, hold_ms: u64) -> Option<TalkDenyReason> {
        let mut probe = self.clone();
        match probe.admit(now, hold_ms) {
            Err(TalkDenyReason::Busy) | Ok(_) => None,
            Err(reason) => Some(reason),
        }
    }

    /// Milliseconds of noise detection paused within the budget window ending at `now`.
    pub fn used_ms(&self, now: u64) -> u64 {
        let running = self.pause.map(|p| Span {
            start: p.start,
            end: p.end_at.unwrap_or(now),
        });
        self.budget.used_ms(now, running)
    }
}
