//! The core's two kinds of time. The core never reads a clock itself: the platform passes a
//! reading of its monotonic clock with every call, and these types keep a point on that clock
//! from being mixed up with a length of time.

/// A reading of the monotonic clock in milliseconds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct MonoMs(u64);

/// A length of time in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct DurationMs(u64);

impl MonoMs {
    pub(crate) const fn new(ms: u64) -> Self {
        Self(ms)
    }

    pub(crate) const fn as_millis(self) -> u64 {
        self.0
    }

    /// The time from `earlier` to `self`; zero if the clock reads earlier.
    pub(crate) fn since(self, earlier: MonoMs) -> DurationMs {
        DurationMs(self.0.saturating_sub(earlier.0))
    }

    /// The reading `d` later; the clock saturates instead of wrapping.
    pub(crate) fn after(self, d: DurationMs) -> MonoMs {
        MonoMs(self.0.saturating_add(d.0))
    }

    /// The reading `d` earlier, or `None` when that lies before the clock started.
    pub(crate) fn checked_before(self, d: DurationMs) -> Option<MonoMs> {
        self.0.checked_sub(d.0).map(MonoMs)
    }
}

impl DurationMs {
    pub(crate) const ZERO: DurationMs = DurationMs(0);

    pub(crate) const fn new(ms: u64) -> Self {
        Self(ms)
    }

    pub(crate) const fn from_secs(s: u64) -> Self {
        Self(s.saturating_mul(1000))
    }

    pub(crate) const fn as_millis(self) -> u64 {
        self.0
    }

    pub(crate) fn saturating_add(self, other: DurationMs) -> DurationMs {
        DurationMs(self.0.saturating_add(other.0))
    }

    pub(crate) fn saturating_sub(self, other: DurationMs) -> DurationMs {
        DurationMs(self.0.saturating_sub(other.0))
    }
}

#[cfg(test)]
mod tests;
