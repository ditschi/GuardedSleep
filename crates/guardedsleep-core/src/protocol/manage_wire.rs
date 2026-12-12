//! The manage-places messages between a manager parent and a baby hub (`parent-manager-role`).
//! A place is named by a per-run random `id` of the hub, never by anything derived from a key.

use serde::{Deserialize, Serialize};

use super::words::WireWord;

/// The most places a list carries: one per saved parent pairing of a baby hub.
pub const MAX_MANAGED_PLACES: usize = 10;

/// Removals per session of the baby unit: the budget that bounds a stolen manager unit.
pub const MAX_MANAGE_CHANGES: u8 = 3;

/// One saved parent device in the manager's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct ManagedPlace {
    /// The hub's random id of this place for the running session.
    pub id: u32,
    /// The device name the parent itself sent in its pin, never the baby's local connection name.
    pub name: String,
    pub connected: bool,
    pub manager: bool,
    /// This is the requesting device.
    pub you: bool,
    /// The baby unit would accept a removal of this place right now.
    pub removable: bool,
}

/// The baby unit's answer to a removal request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum ManageOutcome {
    /// The saved pairing is gone.
    Removed,
    /// Refused, with the plain reply "Only the baby device can do that".
    OnlyBabyDevice,
    /// The budget of manage actions of this session is used up ("No more changes tonight").
    NoMoreChanges,
}

impl WireWord for ManageOutcome {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "removed" => Some(ManageOutcome::Removed),
            "only_baby_device" => Some(ManageOutcome::OnlyBabyDevice),
            "no_more_changes" => Some(ManageOutcome::NoMoreChanges),
            _ => None,
        }
    }
}

impl ManageOutcome {
    pub(super) fn word(self) -> &'static str {
        match self {
            ManageOutcome::Removed => "removed",
            ManageOutcome::OnlyBabyDevice => "only_baby_device",
            ManageOutcome::NoMoreChanges => "no_more_changes",
        }
    }
}
