//! Shared test input of the protocol tests.

use crate::protocol::{DataMessage, parse_data_message};

pub(super) const AID: &str = "00112233445566778899aabbccddeeff";

/// Parses a DataChannel message at the current protocol version.
pub(super) fn parse(raw: &str) -> Option<DataMessage> {
    parse_data_message(raw)
}

/// Parses the `device_status` message with `extra` fields appended (a leading comma included).
pub(super) fn parse_status(extra: &str) -> Option<DataMessage> {
    parse(&format!(r#"{{"type":"device_status","v":3{extra}}}"#))
}
