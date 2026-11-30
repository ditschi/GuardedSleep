//! Unit tests of talk-back, one module per topic.

mod admission;
mod budget;
mod playback;
mod vocabulary;

use crate::time::{DurationMs, MonoMs};

/// A point on the monotonic clock.
fn at(ms: u64) -> MonoMs {
    MonoMs::new(ms)
}

/// A length of time.
fn ms(n: u64) -> DurationMs {
    DurationMs::new(n)
}
