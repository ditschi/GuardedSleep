//! Optional scalar fields. All three outcomes of a field are kept apart: `Some(None)` is an
//! absent field, `Some(Some(v))` a valid value and `None` a present but wrong one, which rejects
//! the whole message.

use std::ops::RangeInclusive;

use serde_json::{Map, Value};

use super::fields::as_uint;

/// The range of a share such as a battery level or an RMS.
pub(super) const UNIT_INTERVAL: RangeInclusive<f64> = 0.0..=1.0;

pub(super) fn opt_bool(o: &Map<String, Value>, key: &str) -> Option<Option<bool>> {
    match o.get(key) {
        None => Some(None),
        Some(Value::Bool(b)) => Some(Some(*b)),
        Some(_) => None,
    }
}

/// An optional whole number of at most `max`.
pub(super) fn opt_uint(o: &Map<String, Value>, key: &str, max: u64) -> Option<Option<u64>> {
    match o.get(key) {
        None => Some(None),
        Some(v) => as_uint(v).filter(|n| *n <= max).map(Some),
    }
}

/// An optional number inside `range`.
pub(super) fn opt_number_in(
    o: &Map<String, Value>,
    key: &str,
    range: RangeInclusive<f64>,
) -> Option<Option<f64>> {
    match o.get(key) {
        None => Some(None),
        Some(v) => v.as_f64().filter(|n| range.contains(n)).map(Some),
    }
}
