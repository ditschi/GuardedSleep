//! Turns the 10 Hz RMS samples into loud periods using the core's gate view. Observation only: a
//! period never feeds the alert path.

use std::collections::VecDeque;

use guardedsleep_core::noise::{GateObserver, ObservedChange};

const LEAD_IN_MS: u64 = 2_000;
const CAP_MS: u64 = 30_000;
/// Samples older than this cannot belong to a stretch that is still waiting to fire.
const KEEP_MS: u64 = 120_000;

/// A finished segment of a loud period: at most 30 s, cut at the cap while the gate stays loud.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Period {
    /// Segment start: for index 0, 2 s before the noisy stretch that made the gate loud; for a
    /// follow-on segment, the end of the previous one (contiguous, no overlap).
    pub start_ms: u64,
    /// Segment end: the sample at which the gate turned quiet, or `start_ms + 30 s` at the cap.
    pub end_ms: u64,
    /// Highest RMS sample from `start_ms` to the end (index 0 includes the stretch that made the
    /// gate loud).
    pub peak_rms: f64,
    /// Position in the loud period: 0 for the first segment, then 1, 2, ...
    pub index: u32,
}

#[derive(Debug, Clone)]
struct Open {
    start_ms: u64,
    peak_rms: f64,
    index: u32,
    /// Set when the gate turned quiet; the segment ends there once it fits under the cap.
    quiet_at: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct Collector {
    observer: GateObserver,
    recent: VecDeque<(u64, f64)>,
    open: Option<Open>,
    paused: bool,
}

impl Collector {
    pub fn new(threshold: f64, hold_ms: u64) -> Self {
        Self {
            observer: GateObserver::new(threshold, hold_ms),
            recent: VecDeque::new(),
            open: None,
            paused: false,
        }
    }

    pub fn set_params(&mut self, threshold: f64, hold_ms: u64) {
        self.observer.set_params(threshold, hold_ms);
    }

    /// While paused (`NoisePaused`) the collector is fed nothing; when the pause ends the hold
    /// restarts at `now_ms`, as the core's gate does.
    pub fn pause(&mut self, paused: bool, now_ms: u64) {
        if self.paused && !paused {
            self.observer.restart_hold(now_ms);
        }
        self.paused = paused;
    }

    fn peak_since(&self, start_ms: u64) -> f64 {
        self.recent
            .iter()
            .filter(|&&(t, _)| t >= start_ms)
            .fold(0.0_f64, |m, &(_, r)| m.max(r))
    }

    /// Feeds one RMS sample (0..1); returns a segment once it is finished (gate quiet or cap).
    /// At most one segment per call: when the gate fires late and several caps are already due,
    /// the next calls deliver the rest.
    pub fn sample(&mut self, now_ms: u64, rms: f64) -> Option<Period> {
        if self.paused {
            return None;
        }
        self.recent.push_back((now_ms, rms));
        while self
            .recent
            .front()
            .is_some_and(|&(t, _)| now_ms.saturating_sub(t) > KEEP_MS)
        {
            self.recent.pop_front();
        }
        self.observe();
        self.next_segment()
    }

    /// Applies the gate's verdict on the newest sample (`recent.back()`, pushed by `sample`) to the open segment.
    fn observe(&mut self) {
        let &(now_ms, rms) = self.recent.back().unwrap_or(&(0, 0.0));
        match self.observer.sample(now_ms, rms) {
            Some(ObservedChange::Loud {
                stretch_start_ms, ..
            }) => {
                let start_ms = stretch_start_ms.saturating_sub(LEAD_IN_MS);
                let peak_rms = self.peak_since(start_ms);
                self.open = Some(Open {
                    start_ms,
                    peak_rms,
                    index: 0,
                    quiet_at: None,
                });
            }
            Some(ObservedChange::Quiet) => {
                if let Some(open) = self.open.as_mut() {
                    open.quiet_at = Some(now_ms);
                }
            }
            None => {
                if let Some(open) = self.open.as_mut() {
                    open.peak_rms = open.peak_rms.max(rms);
                }
            }
        }
    }

    /// The segment that is finished at `now_ms`, if any; opens its follow-on at the cap.
    fn next_segment(&mut self) -> Option<Period> {
        let &(now_ms, _) = self.recent.back()?;
        let open = self.open.as_ref()?;
        let cap_at = open.start_ms + CAP_MS;
        if let Some(end_ms) = open.quiet_at.filter(|&q| q <= cap_at) {
            let period = Period {
                start_ms: open.start_ms,
                end_ms,
                peak_rms: open.peak_rms,
                index: open.index,
            };
            self.open = None;
            return Some(period);
        }
        if now_ms >= cap_at {
            let period = Period {
                start_ms: open.start_ms,
                end_ms: cap_at,
                peak_rms: open.peak_rms,
                index: open.index,
            };
            let next = Open {
                start_ms: cap_at,
                peak_rms: self.peak_since(cap_at),
                index: open.index + 1,
                quiet_at: open.quiet_at,
            };
            self.open = Some(next);
            return Some(period);
        }
        None
    }
}
