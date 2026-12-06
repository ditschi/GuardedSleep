//! `device_status.other_parent`: the other parent device of a baby hub.

use serde::{Deserialize, Serialize};

use super::words::WireWord;

/// The other parent device of a baby hub, from this recipient's point of view
/// (`multi-parent-pairings`). The field is left out when the baby does not tell (older peer).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum OtherParent {
    /// There is no second parent pairing.
    None,
    /// The other parent is linked.
    Connected,
    /// The other parent is paired but not linked.
    Absent,
}

impl WireWord for OtherParent {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "none" => Some(OtherParent::None),
            "connected" => Some(OtherParent::Connected),
            "absent" => Some(OtherParent::Absent),
            _ => None,
        }
    }
}
