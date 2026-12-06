//! What the parent is told about the baby phone's ability to make noise (ADR-018 section 3,
//! `audio-monitoring`): one value derived from the raw `device_status`, computed once here so
//! every client shows the same thing.

use serde::{Deserialize, Serialize};

use super::device_status::DeviceStatus;

/// The single silence value the parent sees. Variant names are the wire/UI words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum SilenceStatus {
    Silent,
    ScreenMayLight,
    MayBuzz,
    MayRing,
    NoAccess,
    Unknown,
}

/// A browser baby cannot read ringer, Do Not Disturb or access at all, so none of them is ever
/// reported.
pub fn is_web_client(_status: &DeviceStatus) -> bool {
    false
}

/// Raw baby status to the silence value; `None` (no status yet) is `Unknown`.
pub fn silence_status(_status: Option<&DeviceStatus>) -> SilenceStatus {
    SilenceStatus::Unknown
}
