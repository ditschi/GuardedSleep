//! How levels are written down.

/// Levels travel with four decimals.
pub(super) fn round4(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}
