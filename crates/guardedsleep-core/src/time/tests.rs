//! The clock arithmetic saturates instead of wrapping and never goes negative.

use super::{DurationMs, MonoMs};

#[test]
fn since_is_zero_when_the_clock_reads_earlier() {
    assert_eq!(MonoMs::new(5).since(MonoMs::new(9)), DurationMs::ZERO);
    assert_eq!(MonoMs::new(9).since(MonoMs::new(5)), DurationMs::new(4));
}

#[test]
fn after_saturates_at_the_end_of_the_clock() {
    let late = MonoMs::new(u64::MAX - 1);
    assert_eq!(late.after(DurationMs::new(10)).as_millis(), u64::MAX);
}

#[test]
fn checked_before_is_none_before_the_clock_started() {
    assert_eq!(
        MonoMs::new(10).checked_before(DurationMs::new(4)),
        Some(MonoMs::new(6))
    );
    assert_eq!(MonoMs::new(3).checked_before(DurationMs::new(4)), None);
}

#[test]
fn durations_add_and_subtract_with_saturation() {
    let d = DurationMs::from_secs(2);
    assert_eq!(d.as_millis(), 2_000);
    assert_eq!(d.saturating_sub(DurationMs::new(5_000)), DurationMs::ZERO);
    assert_eq!(
        DurationMs::new(u64::MAX).saturating_add(d).as_millis(),
        u64::MAX
    );
}
