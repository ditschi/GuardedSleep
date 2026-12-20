//! The vocabulary of the child state messages (`one-quiet-rule` D5, `link-supervision` "Child state
//! messages").

use serde::{Deserialize, Serialize};

use super::words::WireWord;

/// What a `child_state` or a `child_state_other` says. `None` exists only from the hub to the
/// other parent (an explicit "no state").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChildStateMode {
    Visit,
    Stay,
    Refresh,
    End,
    None,
}

/// Why a state ended. Only the hub sets `Lost` and `Unconfirmed`; a parent that sends one is
/// rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChildStateReason {
    Ended,
    Unanswered,
    Unconfirmed,
    Stopped,
    Lost,
}

impl ChildStateMode {
    /// The word on the wire.
    pub(super) fn word(self) -> &'static str {
        match self {
            ChildStateMode::Visit => "visit",
            ChildStateMode::Stay => "stay",
            ChildStateMode::Refresh => "refresh",
            ChildStateMode::End => "end",
            ChildStateMode::None => "none",
        }
    }
}

impl ChildStateReason {
    /// The word on the wire.
    pub(super) fn word(self) -> &'static str {
        match self {
            ChildStateReason::Ended => "ended",
            ChildStateReason::Unanswered => "unanswered",
            ChildStateReason::Unconfirmed => "unconfirmed",
            ChildStateReason::Stopped => "stopped",
            ChildStateReason::Lost => "lost",
        }
    }
}

impl WireWord for ChildStateMode {
    fn from_word(word: &str) -> Option<Self> {
        [
            ChildStateMode::Visit,
            ChildStateMode::Stay,
            ChildStateMode::Refresh,
            ChildStateMode::End,
            ChildStateMode::None,
        ]
        .into_iter()
        .find(|m| m.word() == word)
    }
}

impl WireWord for ChildStateReason {
    fn from_word(word: &str) -> Option<Self> {
        [
            ChildStateReason::Ended,
            ChildStateReason::Unanswered,
            ChildStateReason::Unconfirmed,
            ChildStateReason::Stopped,
            ChildStateReason::Lost,
        ]
        .into_iter()
        .find(|r| r.word() == word)
    }
}
