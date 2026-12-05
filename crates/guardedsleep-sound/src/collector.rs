//! Turns the 10 Hz RMS samples into loud periods using the core's gate view. Observation only: a
//! period never feeds the alert path.

/// A finished loud period.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Period {
    /// Snippet start: 2 s before the start of the noisy stretch that made the gate loud.
    pub start_ms: u64,
    /// Snippet end: the sample at which the gate turned quiet, or `start_ms + 30 s` at the cap.
    pub end_ms: u64,
    /// Highest RMS sample from the moment the gate turned loud to the end.
    pub peak_rms: f64,
    /// True when the 30 s cap ended the period while the gate was still loud.
    pub capped: bool,
}

#[derive(Debug, Clone)]
pub struct Collector {}

impl Collector {
    pub fn new(_threshold: f64, _hold_ms: u64) -> Self {
        Self {}
    }

    pub fn set_params(&mut self, _threshold: f64, _hold_ms: u64) {}

    /// While paused (`NoisePaused`) the collector is fed nothing; when the pause ends the hold
    /// restarts at `now_ms`, as the core's gate does.
    pub fn pause(&mut self, _paused: bool, _now_ms: u64) {}

    /// Feeds one RMS sample (0..1); returns a period once it is finished (gate quiet or cap).
    pub fn sample(&mut self, _now_ms: u64, _rms: f64) -> Option<Period> {
        None
    }
}
