//! RMS threshold + hold gate with a sliding window (`audio-monitoring` "Local noise detection").
//!
//! Speech and crying come in bursts, so a single sample below the threshold must not restart the
//! hold time. Each sample counts for the time since the previous one (at most
//! [`MAX_SAMPLE_COVER_MS`]). A noisy stretch starts at the first loud sample and ends after
//! [`RELEASE_MS`] without one. The gate turns loud on a sample at or above the threshold when the
//! stretch lasted at least the hold time and the loud samples cover at least half of the last hold
//! time; only that last hold time counts, whatever came before.
//!
//! The module also holds the room-activity measure (`activity.rs`), which shares the sample cover
//! and raises no alert.

// Ids and samples arrive from the platform: return errors instead of panicking (AGENTS.md §5.3).
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use crate::time::DurationMs;

mod activity;
mod gate;
mod observer;
mod stretch;
mod window;

#[cfg(test)]
mod tests;

pub(crate) use activity::ActivityWindow;
pub(crate) use gate::{GateChange, GateParams, NoiseGate};
pub use observer::{GateObserver, ObservedChange};

/// Lowest noise threshold any message or setting may carry (about -56 dBFS). One constant for the
/// `DeviceStatus` parser, the link config clamp, the vectors and the clients (through the
/// bindings), so a status with a quiet threshold is never rejected whole.
pub const MIN_NOISE_THRESHOLD: f64 = 0.0015;
pub const MAX_NOISE_THRESHOLD: f64 = 1.0;
/// Range of the hold a message or setting may carry.
pub const MIN_NOISE_HOLD_MS: u64 = 1_000;
pub const MAX_NOISE_HOLD_MS: u64 = 15_000;

/// Whether a gate is risky for a baby monitor: a threshold above -30 dBFS or a hold above 10 s
/// (`parent-adjusts-sensitivity` D3). It warns and never blocks; a tail is not risky for alarms.
#[must_use]
pub fn is_risky_gate(threshold: f64, hold_ms: u64) -> bool {
    gate_warning(threshold, hold_ms) != GateWarning::None
}

/// Which warning a gate earns (`parent-adjusts-sensitivity` D3). Both lines strictly "above". A
/// deaf threshold wins over a late hold: it is the worse failure for a sleeping baby.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateWarning {
    None,
    /// The hold is above 10 s: alerts come late.
    AlertsLate,
    /// The threshold is above -30 dBFS: the baby device may not hear quiet crying.
    MayNotHearQuietCrying,
}

impl GateWarning {
    /// The stable key a binding without enums (wasm) hands to its client.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::AlertsLate => "alerts_late",
            Self::MayNotHearQuietCrying => "may_not_hear_quiet_crying",
        }
    }
}

#[must_use]
pub fn gate_warning(threshold: f64, hold_ms: u64) -> GateWarning {
    if threshold > RISKY_THRESHOLD_DBFS_30 {
        GateWarning::MayNotHearQuietCrying
    } else if hold_ms > RISKY_HOLD_MS {
        GateWarning::AlertsLate
    } else {
        GateWarning::None
    }
}

/// The warning lines: -30 dBFS as a linear level (10^(-30/20)) and 10 s.
const RISKY_THRESHOLD_DBFS_30: f64 = 0.031_622_776_601_683_8;
const RISKY_HOLD_MS: u64 = 10_000;

/// Range of the window of the loud-time rule a message or setting may carry.
pub const MIN_NOISE_WINDOW_MS: u64 = 2_000;
pub const MAX_NOISE_WINDOW_MS: u64 = 60_000;

/// The fields of a gate change that passed [`validate_gate_params`]; an absent one is `None`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GateFields {
    pub(crate) threshold: Option<f64>,
    pub(crate) hold_ms: Option<u64>,
    pub(crate) window_ms: Option<u64>,
}

/// The present fields of a gate change, all or nothing: `None` unless at least one field is
/// present and every present field is finite and inside the range the baby's own Settings accept,
/// and a window sent with a hold time is at least twice that hold time. A window alone is checked
/// against the stored hold time by [`resolve_gate_change`].
pub(crate) fn validate_gate_params(
    threshold: Option<f64>,
    hold_ms: Option<u64>,
    window_ms: Option<u64>,
) -> Option<GateFields> {
    let present = [threshold.is_some(), hold_ms.is_some(), window_ms.is_some()];
    if !present.contains(&true) {
        return None;
    }
    let threshold_ok =
        threshold.is_none_or(|t| (MIN_NOISE_THRESHOLD..=MAX_NOISE_THRESHOLD).contains(&t));
    let hold_ok = hold_ms.is_none_or(|h| (MIN_NOISE_HOLD_MS..=MAX_NOISE_HOLD_MS).contains(&h));
    let window_ok =
        window_ms.is_none_or(|w| (MIN_NOISE_WINDOW_MS..=MAX_NOISE_WINDOW_MS).contains(&w));
    let pair_ok = match (hold_ms, window_ms) {
        (Some(h), Some(w)) => w >= h.saturating_mul(2),
        _ => true,
    };
    (threshold_ok && hold_ok && window_ok && pair_ok).then_some(GateFields {
        threshold,
        hold_ms,
        window_ms,
    })
}

/// The hold time and the window a link has stored (ms).
#[derive(Debug, Clone, Copy)]
pub(crate) struct StoredGate {
    pub(crate) hold_ms: u64,
    pub(crate) window_ms: u64,
}

/// The hold time and the window a gate change carries (ms), each when present.
#[derive(Debug, Clone, Copy)]
pub(crate) struct GateChangeRequest {
    pub(crate) hold_ms: Option<u64>,
    pub(crate) window_ms: Option<u64>,
}

/// The window to store after a gate change, or `None` when the change is rejected: a window sent
/// alone must be at least twice the hold time stored, and a hold time alone raises a window that is
/// too small to twice the hold time and never lowers it (`alarm-on-intermittent-crying` slice 2).
pub(crate) fn resolve_gate_change(stored: StoredGate, change: GateChangeRequest) -> Option<u64> {
    let hold_ms = change.hold_ms.unwrap_or(stored.hold_ms);
    match change.window_ms {
        Some(w) => (w >= hold_ms.saturating_mul(2)).then_some(w),
        None => Some(stored.window_ms.max(hold_ms.saturating_mul(2))),
    }
}

/// A sample covers at most this long, so a throttled sampler cannot make one sample count for
/// minutes.
pub const MAX_SAMPLE_COVER_MS: u64 = 1_000;
/// Time without a loud sample that ends a noisy stretch and releases a loud gate.
pub const RELEASE_MS: u64 = 2_000;
/// What the first sample after a start or restart covers: the platform's nominal interval.
const NOMINAL_SAMPLE_MS: u64 = 100;
const NOMINAL_SAMPLE: DurationMs = DurationMs::new(NOMINAL_SAMPLE_MS);
const MAX_SAMPLE_COVER: DurationMs = DurationMs::new(MAX_SAMPLE_COVER_MS);
const RELEASE: DurationMs = DurationMs::new(RELEASE_MS);
/// Loud samples this close together share one run of the window buffer.
const RUN_SPAN: DurationMs = DurationMs::new(NOMINAL_SAMPLE_MS);
/// The event window: how long after the last loud sample of a full alarm a short sound is a
/// re-report of that event (`alarm-on-intermittent-crying`).
pub const NOISE_EVENT_QUIET_MS: u64 = 120_000;
/// A link re-reports at most once per this time (exactly this long after is allowed).
pub const REREPORT_MIN_GAP_MS: u64 = 30_000;
/// The loud time since the gate turned quiet that makes a re-report.
const REREPORT_LOUD_MS: u64 = 1_000;
const NOISE_EVENT_QUIET: DurationMs = DurationMs::new(NOISE_EVENT_QUIET_MS);
const REREPORT_MIN_GAP: DurationMs = DurationMs::new(REREPORT_MIN_GAP_MS);
const REREPORT_LOUD: DurationMs = DurationMs::new(REREPORT_LOUD_MS);
/// The window W of the loud-time rule until it is a setting (slice 2).
pub(crate) const DEFAULT_WINDOW: DurationMs = DurationMs::new(20_000);

// The release must outlast a full sample cover, or one sparse sample would end a stretch.
const _: () = assert!(RELEASE_MS >= MAX_SAMPLE_COVER_MS);

// Room activity (activity.rs)
/// The window room activity looks at and the loud time in it that makes the room active.
const ACTIVITY_WINDOW: DurationMs = DurationMs::new(60_000);
const ACTIVITY_LOUD: DurationMs = DurationMs::new(6_000);
/// Hard bound on the activity buffer (one minute at 10 Hz is 600 entries).
const MAX_ACTIVITY_ENTRIES: usize = 1_024;
