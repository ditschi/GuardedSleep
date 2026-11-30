//! The gate: loud on a held stretch of loud samples, quiet after the release time.

use super::stretch::Stretch;
use super::window::{Entry, Window};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GateChange {
    Loud { rms: f64 },
    Quiet,
}

#[derive(Debug, Clone)]
pub struct NoiseGate {
    pub(super) threshold: f64,
    pub(super) hold_ms: u64,
    pub(super) window: Window,
    pub(super) prev_at: Option<u64>,
    pub(super) stretch: Stretch,
    pub(super) loud: bool,
    pub(super) last_rms: f64,
}

impl NoiseGate {
    pub fn new(threshold: f64, hold_ms: u64) -> Self {
        Self {
            threshold,
            hold_ms,
            window: Window::default(),
            prev_at: None,
            stretch: Stretch::default(),
            loud: false,
            last_rms: 0.0,
        }
    }

    pub fn last_rms(&self) -> f64 {
        self.last_rms
    }

    /// True while the gate is in its loud state (a change to loud was reported, quiet has not
    /// followed).
    pub fn is_loud(&self) -> bool {
        self.loud
    }

    pub fn threshold(&self) -> f64 {
        self.threshold
    }

    pub fn hold_ms(&self) -> u64 {
        self.hold_ms
    }

    /// Applies new parameters to the running gate. The loud/quiet state and the window are kept,
    /// so a change never fires a fresh alert by itself: a lowered threshold or shortened hold can
    /// only make the next sample fire sooner, a raised threshold ends an ongoing loud state with
    /// the usual `Quiet` once no sample has reached it for [`RELEASE_MS`].
    pub fn set_params(&mut self, threshold: f64, hold_ms: u64) {
        self.threshold = threshold;
        self.hold_ms = hold_ms;
    }

    /// Forgets the counted history and keeps the loud/quiet state: the gate was not fed for a
    /// while (a talk paused it) and the next loud sample starts a fresh stretch. A loud gate is
    /// not released at once, the release time starts now.
    pub fn restart_hold(&mut self, now_ms: u64) {
        self.window.clear();
        self.prev_at = None;
        self.stretch.since = None;
        self.stretch.last_loud_at = Some(now_ms);
    }

    /// Feed one RMS sample (0..1). Returns a change only on transitions.
    pub fn sample(&mut self, now_ms: u64, rms: f64) -> Option<GateChange> {
        let rms = if rms.is_finite() {
            rms.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.last_rms = rms;
        let covered_ms = self.cover_of(now_ms);
        self.prev_at = Some(now_ms);
        let is_loud_sample = rms >= self.threshold;

        // A stretch that saw no loud sample for the release time is over, before this sample
        // may start a new one.
        let expired = self.stretch.is_expired(now_ms);
        if expired {
            self.stretch.since = None;
            self.window.clear();
        }
        if is_loud_sample {
            self.stretch.note_loud(now_ms);
        }
        let entry = Entry {
            at_ms: now_ms,
            covered_ms,
            loud: is_loud_sample,
        };
        self.window.push(entry, self.hold_ms);

        if is_loud_sample {
            self.on_loud_sample(now_ms, rms)
        } else {
            self.on_quiet_sample(expired)
        }
    }
}
