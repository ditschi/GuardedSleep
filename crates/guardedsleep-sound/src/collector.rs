//! Turns the 10 Hz RMS samples into loud periods using the core's gate view. Observation only: a
//! period never feeds the alert path.

use std::collections::VecDeque;

use guardedsleep_core::noise::{GateObserver, ObservedChange};

const LEAD_IN_MS: u64 = 2_000;
const CAP_MS: u64 = 30_000;
/// Samples older than this cannot belong to a stretch that is still waiting to fire.
const KEEP_MS: u64 = 120_000;

/// A finished loud period.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Period {
    /// Snippet start: 2 s before the start of the noisy stretch that made the gate loud.
    pub start_ms: u64,
    /// Snippet end: the sample at which the gate turned quiet, or `start_ms + 30 s` at the cap.
    pub end_ms: u64,
    /// Highest RMS sample from `start_ms` to the end (includes the stretch that made the gate loud).
    pub peak_rms: f64,
    /// True when the 30 s cap ended the period while the gate was still loud.
    pub capped: bool,
}

#[derive(Debug, Clone)]
struct Open {
    start_ms: u64,
    peak_rms: f64,
}

#[derive(Debug, Clone)]
pub struct Collector {
    observer: GateObserver,
    recent: VecDeque<(u64, f64)>,
    open: Option<Open>,
    /// A period that hit the cap stays quiet until the gate has turned quiet once.
    capped_out: bool,
    paused: bool,
}

impl Collector {
    pub fn new(threshold: f64, hold_ms: u64) -> Self {
        Self {
            observer: GateObserver::new(threshold, hold_ms),
            recent: VecDeque::new(),
            open: None,
            capped_out: false,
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

    /// Feeds one RMS sample (0..1); returns a period once it is finished (gate quiet or cap).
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
        match self.observer.sample(now_ms, rms) {
            Some(ObservedChange::Loud {
                stretch_start_ms, ..
            }) => {
                let start_ms = stretch_start_ms.saturating_sub(LEAD_IN_MS);
                let peak_rms = self
                    .recent
                    .iter()
                    .filter(|&&(t, _)| t >= start_ms)
                    .fold(0.0_f64, |m, &(_, r)| m.max(r));
                self.open = Some(Open { start_ms, peak_rms });
                self.capped_out = false;
            }
            Some(ObservedChange::Quiet) => {
                self.capped_out = false;
                let open = self.open.take()?;
                return Some(Period {
                    start_ms: open.start_ms,
                    end_ms: now_ms,
                    peak_rms: open.peak_rms,
                    capped: false,
                });
            }
            None => {
                if let Some(open) = self.open.as_mut() {
                    open.peak_rms = open.peak_rms.max(rms);
                }
            }
        }
        let open = self.open.as_ref()?;
        if now_ms >= open.start_ms + CAP_MS && !self.capped_out {
            let period = Period {
                start_ms: open.start_ms,
                end_ms: open.start_ms + CAP_MS,
                peak_rms: open.peak_rms,
                capped: true,
            };
            self.open = None;
            self.capped_out = true;
            return Some(period);
        }
        None
    }
}
