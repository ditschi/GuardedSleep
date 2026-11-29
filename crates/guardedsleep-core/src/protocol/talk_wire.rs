//! The talk-back vocabulary of `device_status` and the talk messages (`talk-back` spec).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::fields::as_uint;
use super::words::WireWord;

/// Largest `talk_retry_in_ms` and `retry_in_ms` accepted on the wire (one hour).
pub const MAX_TALK_RETRY_MS: u64 = 3_600_000;

/// Whether the baby unit lets this parent talk (`device_status.talk`, `talk-back` "Honest
/// playability").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum TalkStatus {
    On,
    /// Switched off for this pairing on the baby unit.
    Off,
    /// The baby unit would not make a talk audible right now.
    Muted,
    /// This parent's answer has no talk line.
    Unsupported,
}

/// Who talks to the child right now, from the recipient's point of view
/// (`device_status.talker`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum Talker {
    None,
    /// The recipient itself.
    You,
    /// Another parent device.
    Other,
}

/// `device_status.talk_audible`: the baby unit's own microphone could not hear three talks in a
/// row, so the voice may not be audible there. A warning only, never a denial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum TalkAudible {
    Ok,
    Uncertain,
}

/// The baby unit's playback check of one talk (`talk_playback`, `talk-back` "Playback check").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum PlaybackResult {
    Heard,
    Unconfirmed,
    /// The check could not decide; it counts for nothing and shows no warning.
    Unknown,
}

/// Why the baby unit denied a `talk_request`. The retry hints are milliseconds from the denial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum TalkDenyReason {
    Off,
    Unsupported,
    Muted,
    Busy,
    Cooldown { retry_in_ms: u64 },
    Budget { retry_in_ms: u64 },
    Rate,
}

/// Why a talk ended, as the optional `reason` of `talk_end` says. A peer that does not send it
/// leaves the receiver to infer the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum TalkEndWire {
    /// The parent let go (or gave up).
    Released,
    /// The baby's 30 second limit (or the clamped limit of the budget).
    Limit,
    /// Talk-back was switched off on the baby unit.
    SwitchedOff,
    /// The link is being stopped on purpose.
    Link,
}

impl WireWord for TalkStatus {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "on" => Some(TalkStatus::On),
            "off" => Some(TalkStatus::Off),
            "muted" => Some(TalkStatus::Muted),
            "unsupported" => Some(TalkStatus::Unsupported),
            _ => None,
        }
    }
}

impl WireWord for Talker {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "none" => Some(Talker::None),
            "you" => Some(Talker::You),
            "other" => Some(Talker::Other),
            _ => None,
        }
    }
}

impl WireWord for TalkAudible {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "ok" => Some(TalkAudible::Ok),
            "uncertain" => Some(TalkAudible::Uncertain),
            _ => None,
        }
    }
}

impl WireWord for TalkEndWire {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "released" => Some(TalkEndWire::Released),
            "limit" => Some(TalkEndWire::Limit),
            "switched_off" => Some(TalkEndWire::SwitchedOff),
            "link" => Some(TalkEndWire::Link),
            _ => None,
        }
    }
}

impl WireWord for PlaybackResult {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "heard" => Some(PlaybackResult::Heard),
            "unconfirmed" => Some(PlaybackResult::Unconfirmed),
            "unknown" => Some(PlaybackResult::Unknown),
            _ => None,
        }
    }
}

impl TalkDenyReason {
    /// The reason of a `talk_deny`: an unknown reason, or a cooldown or budget without its retry
    /// hint, is `None` (the denial still counts, only its cause is unknown).
    pub(super) fn from_fields(o: &Map<String, Value>) -> Option<TalkDenyReason> {
        let retry = || as_uint(o.get("retry_in_ms")?).filter(|n| *n <= MAX_TALK_RETRY_MS);
        match o.get("reason")?.as_str()? {
            "off" => Some(TalkDenyReason::Off),
            "unsupported" => Some(TalkDenyReason::Unsupported),
            "muted" => Some(TalkDenyReason::Muted),
            "busy" => Some(TalkDenyReason::Busy),
            "cooldown" => retry().map(|retry_in_ms| TalkDenyReason::Cooldown { retry_in_ms }),
            "budget" => retry().map(|retry_in_ms| TalkDenyReason::Budget { retry_in_ms }),
            "rate" => Some(TalkDenyReason::Rate),
            _ => None,
        }
    }
}
