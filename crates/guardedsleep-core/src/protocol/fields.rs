//! Readers for the fields of an untrusted JSON object, and the writer for numbers.

use serde_json::{Map, Value};

pub(super) fn object(raw: &str) -> Option<Map<String, Value>> {
    match serde_json::from_str::<Value>(raw).ok()? {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

pub(super) fn string_array(v: &Value) -> Option<Vec<String>> {
    v.as_array()?
        .iter()
        .map(|x| x.as_str().map(str::to_owned))
        .collect()
}

/// A non-negative whole number; JSON writers that print `5.0` for `5` are accepted.
pub(super) fn as_uint(v: &Value) -> Option<u64> {
    if let Some(u) = v.as_u64() {
        return Some(u);
    }
    let f = v.as_f64()?;
    (f >= 0.0 && f.fract() == 0.0 && f < 9.0e15).then_some(f as u64)
}

/// Integral floats serialize without a fractional part, matching `JSON.stringify`.
pub(super) fn json_number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 9.0e15 {
        Value::from(n as i64)
    } else {
        Value::from(n)
    }
}

/// A MAC of exactly 64 hexadecimal digits, lowercased.
pub(super) fn mac_field(o: &Map<String, Value>) -> Option<String> {
    let mac = o.get("mac")?.as_str()?;
    if mac.len() != 64 || !mac.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(mac.to_ascii_lowercase())
}
