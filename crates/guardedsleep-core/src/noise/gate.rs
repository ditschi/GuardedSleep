//! The gate: loud on a held stretch of loud samples, quiet after the release time.

use super::stretch::Stretch;
use super::window::{Cover, Window};
use super::{DEFAULT_WINDOW, MAX_SAMPLE_COVER, NOMINAL_SAMPLE};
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
    prev_loud: bool,
    stretch: Stretch,
    loud: bool,
    last_rms: f64,
    /// The window W of the loud-time rule; slice 2 turns it into a per-link setting.
    window_len: DurationMs,
}

impl NoiseGate {
    pub(crate) fn new(params: GateParams) -> Self {
        Self {
            params,
            window: Window::default(),
            prev_at: None,
            prev_loud: false,
            stretch: Stretch::default(),
            loud: false,
            last_rms: 0.0,
            window_len: DEFAULT_WINDOW,
        }
    }

    /// Test knob for the window W until it is a gate parameter (slice 2).
    #[cfg(test)]
    pub(crate) fn set_window(&mut self, window: DurationMs) {
        self.window_len = window;
    }

    /// The window W in effect, for tests.
    #[cfg(test)]
    pub(crate) fn window_for_test(&self) -> DurationMs {
        self.window_len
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
        self.prev_loud = false;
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
        let is_loud_sample = rms >= self.params.threshold;
        let cover = self.cover_of(now, is_loud_sample);
        self.prev_at = Some(now);
        self.prev_loud = is_loud_sample;

        // A stretch that saw no loud sample for the release time is over, before this sample
        // may start a new one.
        let expired = self.stretch.is_expired(now);
        if expired {
            // The expiry ends the stretch only: the loud time stays and adds up over pauses.
            self.stretch.end();
        }
        if is_loud_sample {
            self.stretch.note_loud(now);
            self.window.push_loud(now, cover);
        }
        self.window
            .prune(now, self.window_len.max(self.params.hold));

        if is_loud_sample {
            self.on_loud_sample(now, rms)
        } else {
            self.on_quiet_sample(expired)
        }
    }

    /// How long this sample covers: the time since the previous one, at most the cap (the old
    /// rule's coverage). The window rule counts a loud sample after a quiet one for one nominal
    /// sample only: the quiet time before it was not loud, so a lone knock after a gap in the
    /// samples never fills a short hold time alone.
    fn cover_of(&self, now: MonoMs, loud: bool) -> Cover {
        let covered = self
            .prev_at
            .map_or(NOMINAL_SAMPLE, |p| now.since(p).min(MAX_SAMPLE_COVER));
        let counted = if loud && !self.prev_loud {
            covered.min(NOMINAL_SAMPLE)
        } else {
            covered
        };
        Cover { covered, counted }
    }

    fn on_loud_sample(&mut self, now: MonoMs, rms: f64) -> Option<GateChange> {
        if self.loud || !self.has_held(now) {
            return None;
        }
        self.loud = true;
        Some(GateChange::Loud { rms })
    }

    /// Either rule opens the gate: the stretch lasted the hold time and its loud samples cover
    /// half of the last hold time, or the loud time of the whole window reaches the hold time.
    fn has_held(&self, now: MonoMs) -> bool {
        let hold = self.params.hold;
        let lasted = self.stretch.lasted(now).is_some_and(|d| d >= hold);
        let loud_cover = self.window.loud_cover(now, hold);
        (lasted && loud_cover.saturating_add(loud_cover) >= hold)
            || self.window.loud_total() >= hold
    }

    /// A quiet sample releases a loud gate once the stretch expired.
    fn on_quiet_sample(&mut self, expired: bool) -> Option<GateChange> {
        if !(self.loud && expired) {
            return None;
        }
        self.loud = false;
        // The loud time that led to an opening is not used for the next one.
        self.window.clear();
        Some(GateChange::Quiet)
    }
}
