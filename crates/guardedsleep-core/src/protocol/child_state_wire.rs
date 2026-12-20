//! The vocabulary of the child state messages (`one-quiet-rule` D5, `link-supervision` "Child state
//! messages"). Red stub: the parser and the encoder do not know these messages yet.

use serde::{Deserialize, Serialize};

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
