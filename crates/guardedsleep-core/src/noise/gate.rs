//! The gate: loud on a held stretch of loud samples, quiet after the release time.

use super::stretch::Stretch;
use super::window::{Entry, Window};
use super::{MAX_SAMPLE_COVER, NOMINAL_SAMPLE};
use crate::time::{DurationMs, MonoMs};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum GateChange {
    Loud { rms: f64 },
    Quiet,
}

/// What the baby's settings make of the gate: the RMS a sample must reach and how long the loud
/// stretch must have been held.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GateParams {
    pub(crate) threshold: f64,
    pub(crate) hold: DurationMs,
}

#[derive(Debug, Clone)]
pub(crate) struct NoiseGate {
    params: GateParams,
    window: Window,
    prev_at: Option<MonoMs>,
    stretch: Stretch,
    loud: bool,
    last_rms: f64,
    /// Stub for slice 1 (`alarm-on-intermittent-crying`): the window W of the loud-time rule.
    /// Not read yet; the green step makes the gate use it, slice 2 turns it into a wire value.
    #[allow(dead_code)] // not read until the window rule lands (tasks.md 1.2)
    window_ms: DurationMs,
}

impl NoiseGate {
    pub(crate) fn new(params: GateParams) -> Self {
        Self {
            params,
            window: Window::default(),
            prev_at: None,
            stretch: Stretch::default(),
            loud: false,
            last_rms: 0.0,
            window_ms: DurationMs::new(20_000),
        }
    }

    /// Test knob for the window W until it is a gate parameter (slice 2).
    #[cfg(test)]
    pub(crate) fn set_window(&mut self, window: DurationMs) {
        self.window_ms = window;
    }

    pub(crate) fn last_rms(&self) -> f64 {
        self.last_rms
    }

    /// True while the gate is in its loud state (a change to loud was reported, quiet has not
    /// followed).
    pub(crate) fn is_loud(&self) -> bool {
        self.loud
    }

    /// When the noisy stretch in progress began, if one is.
    pub(super) fn stretch_start(&self) -> Option<MonoMs> {
        self.stretch.started_at()
    }

    pub(crate) fn params(&self) -> GateParams {
        self.params
    }

    /// Applies new parameters to the running gate. The loud/quiet state and the window are kept,
    /// so a change never fires a fresh alert by itself: a lowered threshold or shortened hold can
    /// only make the next sample fire sooner, a raised threshold ends an ongoing loud state with
    /// the usual `Quiet` once no sample has reached it for [`RELEASE_MS`](super::RELEASE_MS).
    pub(crate) fn set_params(&mut self, params: GateParams) {
        self.params = params;
    }

    /// Forgets the counted history and keeps the loud/quiet state: the gate was not fed for a
    /// while (a talk paused it) and the next loud sample starts a fresh stretch. A loud gate is
    /// not released at once, the release time starts now.
    pub(crate) fn restart_hold(&mut self, now: MonoMs) {
        self.window.clear();
        self.prev_at = None;
        self.stretch.restart(now);
    }

    /// Takes the state of another gate over (the hub's single gate, mirrored by a link).
    pub(crate) fn mirror(&mut self, loud: bool, rms: f64) {
        self.loud = loud;
        self.last_rms = rms;
    }

    /// Feed one RMS sample (0..1). Returns a change only on transitions.
    pub(crate) fn sample(&mut self, now: MonoMs, rms: f64) -> Option<GateChange> {
        let rms = if rms.is_finite() {
            rms.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.last_rms = rms;
        let covered = self.cover_of(now);
        self.prev_at = Some(now);
        let is_loud_sample = rms >= self.params.threshold;

        // A stretch that saw no loud sample for the release time is over, before this sample
        // may start a new one.
        let expired = self.stretch.is_expired(now);
        if expired {
            self.stretch.end();
            self.window.clear();
        }
        if is_loud_sample {
            self.stretch.note_loud(now);
        }
        let entry = Entry {
            at: now,
            covered,
            loud: is_loud_sample,
        };
        self.window.push(entry, self.params.hold);

        if is_loud_sample {
            self.on_loud_sample(now, rms)
        } else {
            self.on_quiet_sample(expired)
        }
    }

    /// How long this sample counts for: the time since the previous one, at most the cap.
    fn cover_of(&self, now: MonoMs) -> DurationMs {
        self.prev_at
            .map_or(NOMINAL_SAMPLE, |p| now.since(p).min(MAX_SAMPLE_COVER))
    }

    fn on_loud_sample(&mut self, now: MonoMs, rms: f64) -> Option<GateChange> {
        if self.loud || !self.has_held(now) {
            return None;
        }
        self.loud = true;
        Some(GateChange::Loud { rms })
    }

    /// The stretch lasted at least the hold time and its loud samples cover at least half of it.
    fn has_held(&self, now: MonoMs) -> bool {
        let hold = self.params.hold;
        let lasted = self.stretch.lasted(now).is_some_and(|d| d >= hold);
        let loud_cover = self.window.loud_cover();
        lasted && loud_cover.saturating_add(loud_cover) >= hold
    }

    /// A quiet sample releases a loud gate once the stretch expired.
    fn on_quiet_sample(&mut self, expired: bool) -> Option<GateChange> {
        if !(self.loud && expired) {
            return None;
        }
        self.loud = false;
        Some(GateChange::Quiet)
    }
}
