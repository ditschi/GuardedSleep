//! The baby's arbitration of talks: one talker, the rate, the cooldown, the budget and the noise
//! pause.

use super::budget::{Budget, PAUSE_OVERHEAD, Span};
use super::{
    TALK_BUDGET_MS, TALK_COOLDOWN_MIN_MS, TALK_MAX_MS, TALK_MIN_GRANT_MS, TALK_NOISE_TAIL_MS,
    TALK_RATE_MS,
};
use crate::protocol::{TalkDenyReason, Talker};
use crate::time::{DurationMs, MonoMs};

const TALK_BUDGET: DurationMs = DurationMs::new(TALK_BUDGET_MS);
const TALK_MAX: DurationMs = DurationMs::new(TALK_MAX_MS);
const TALK_MIN_GRANT: DurationMs = DurationMs::new(TALK_MIN_GRANT_MS);
const TALK_NOISE_TAIL: DurationMs = DurationMs::new(TALK_NOISE_TAIL_MS);

/// The per-link rate limit: at most one request per [`TALK_RATE_MS`]. Every request counts, also
/// a denied one, so a flood stays denied.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RateLimit {
    last_request: Option<MonoMs>,
}

impl RateLimit {
    pub(crate) fn admit(&mut self, now: MonoMs) -> Result<(), TalkDenyReason> {
        let ok = self
            .last_request
            .is_none_or(|t| now.since(t).as_millis() >= TALK_RATE_MS);
        self.last_request = Some(now);
        if ok {
            Ok(())
        } else {
            Err(TalkDenyReason::Rate)
        }
    }
}

/// The pause of the noise gate that one talk causes, and what limits how often it may happen.
///
/// A pause starts when the baby accepts a request (the chime), ends [`TALK_NOISE_TAIL_MS`] after
/// playback ended or the talk was abandoned, and is followed by a cooldown. A talk released before
/// its grant is a short pause like any other and counts toward the budget.
#[derive(Debug, Clone, Default)]
pub(crate) struct TalkArbiter {
    /// The running pause.
    pause: Option<Pause>,
    /// The finished pauses of the budget window.
    pub(super) budget: Budget,
    /// New talks are denied until then (set when a pause ends).
    cooldown_until: MonoMs,
}

#[derive(Debug, Clone, Copy)]
struct Pause {
    start: MonoMs,
    /// The link (slot of a baby hub) whose talk caused the pause.
    owner: u8,
    /// `None` while the talk runs; the end of the tail once playback ended.
    end_at: Option<MonoMs>,
    /// The talk ended because its link dropped: the tail still pauses the gate, but it denies no
    /// request and starts no cooldown (`multi-parent-pairings`, "Talker's link drops").
    dropped: bool,
}

/// `max(10 s, hold + 1 s)`: how long the gate must have run unpaused before the next talk.
pub(super) fn cooldown(hold: DurationMs) -> DurationMs {
    DurationMs::new(TALK_COOLDOWN_MIN_MS).max(hold.saturating_add(DurationMs::from_secs(1)))
}

impl TalkArbiter {
    /// One talker, then the cooldown, then the budget. `Ok(max)` means the request may start a
    /// pause, and the talk may last `max` at most: [`TALK_MAX_MS`], or less when that would take
    /// the pauses of the window over [`TALK_BUDGET_MS`] (chime and tail included). With less than
    /// [`TALK_MIN_GRANT_MS`] left the request is denied as `budget`.
    pub(crate) fn admit(
        &mut self,
        now: MonoMs,
        hold: DurationMs,
    ) -> Result<DurationMs, TalkDenyReason> {
        self.budget.prune(now);
        if let Some(reason) = self.pause_denial(now, hold) {
            return Err(reason);
        }
        if now < self.cooldown_until {
            return Err(TalkDenyReason::Cooldown {
                retry_in_ms: self.cooldown_until.since(now).as_millis(),
            });
        }
        let used = self.used(now);
        let left = TALK_BUDGET
            .saturating_sub(used)
            .saturating_sub(PAUSE_OVERHEAD);
        if left < TALK_MIN_GRANT {
            return Err(TalkDenyReason::Budget {
                retry_in_ms: self.budget.retry(now, used).as_millis(),
            });
        }
        Ok(left.min(TALK_MAX))
    }

    /// Why a running pause denies a request: a running talk is busy; the speaker's tail still
    /// counts as the pause, and the cooldown starts when it ends.
    fn pause_denial(&self, now: MonoMs, hold: DurationMs) -> Option<TalkDenyReason> {
        match self.pause? {
            Pause { end_at: None, .. } => Some(TalkDenyReason::Busy),
            Pause { dropped: true, .. } => None,
            Pause {
                end_at: Some(end), ..
            } => Some(TalkDenyReason::Cooldown {
                retry_in_ms: end.since(now).saturating_add(cooldown(hold)).as_millis(),
            }),
        }
    }

    /// Why a request would not pass right now, ignoring the rate and a running talk: the status the
    /// baby shows (`talk_retry_in_ms`).
    pub(crate) fn blocked(&self, now: MonoMs, hold: DurationMs) -> Option<TalkDenyReason> {
        let mut probe = self.clone();
        match probe.admit(now, hold) {
            Err(TalkDenyReason::Busy) | Ok(_) => None,
            Err(reason) => Some(reason),
        }
    }

    /// Noise detection paused within the budget window ending at `now`.
    pub(crate) fn used(&self, now: MonoMs) -> DurationMs {
        let running = self.pause.map(|p| Span {
            start: p.start,
            end: p.end_at.unwrap_or(now),
        });
        self.budget.used(now, running)
    }

    /// A talk was accepted: the noise gate is paused from now on.
    pub(crate) fn begin_pause(&mut self, now: MonoMs, owner: u8) {
        // A dropped talker's tail is cut short by the next talk, which keeps the gate paused
        // anyway; the dropped pause is charged to the budget up to that point.
        if let Some(Pause {
            start,
            end_at: Some(end),
            dropped: true,
            ..
        }) = self.pause
        {
            self.budget.record(Span {
                start,
                end: end.min(now),
            });
        }
        self.pause = Some(Pause {
            start: now,
            owner,
            end_at: None,
            dropped: false,
        });
    }

    /// Playback ended (or the talk was abandoned): the gate stays paused for the tail.
    pub(crate) fn playback_ended(&mut self, now: MonoMs) {
        if let Some(p) = self.pause.as_mut()
            && p.end_at.is_none()
        {
            p.end_at = Some(now.after(TALK_NOISE_TAIL));
        }
    }

    /// The talker's link dropped: the gate stays paused for the tail like after playback, but the
    /// next talk of any link may start at once, without waiting for the tail or the cooldown.
    pub(crate) fn link_dropped(&mut self, now: MonoMs) {
        self.playback_ended(now);
        if let Some(p) = self.pause.as_mut() {
            p.dropped = true;
        }
    }

    /// Who talks right now, from the point of view of link `me`: `You` for its own running talk,
    /// `Other` while another link of the hub talks, `None` otherwise (the tail is no talk).
    pub(crate) fn talker_for(&self, me: u8) -> Talker {
        match self.pause {
            Some(Pause {
                end_at: None,
                owner,
                ..
            }) => {
                if owner == me {
                    Talker::You
                } else {
                    Talker::Other
                }
            }
            _ => Talker::None,
        }
    }

    /// The noise gate is paused (a talk runs or its tail has not passed).
    pub(crate) fn is_paused(&self) -> bool {
        self.pause.is_some()
    }

    /// Ends the pause when its tail has passed and starts the cooldown. `true` exactly once per
    /// pause: the caller restarts the gate's hold time and tells the parents.
    pub(crate) fn tick(&mut self, now: MonoMs, hold: DurationMs) -> bool {
        let Some(Pause {
            start,
            end_at: Some(end),
            dropped,
            ..
        }) = self.pause
        else {
            return false;
        };
        if now < end {
            return false;
        }
        self.pause = None;
        self.budget.record(Span { start, end });
        if !dropped {
            self.cooldown_until = end.after(cooldown(hold));
        }
        self.budget.prune(now);
        true
    }
}
