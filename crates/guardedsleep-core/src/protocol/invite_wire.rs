//! The invite messages between a trusted manager parent and a baby hub (`parent-invites-parent`).
//! They ride the verified DTLS DataChannel only, never a mailbox, and introduce no key or MAC.

use serde::{Deserialize, Serialize};

use super::words::WireWord;

/// Why the baby unit does not make an invite: an authenticated answer on the DataChannel, so a
/// man in the middle cannot fake it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum InviteRefusal {
    /// The budget of manage actions of this session is used up ("No more changes tonight").
    NoMoreChanges,
    /// One invite is open already.
    Busy,
    /// The baby unit holds the most saved parent devices already.
    Full,
    /// Anything else, for example the baby unit cannot make an invite now.
    Unavailable,
    /// A second device proved the invite while one waited: the invite is burned, start again.
    Burned,
    /// The invite window or the confirmation window ended.
    Expired,
    /// The joining device sent no usable name.
    Unnamed,
    /// The joining device sent no check code (an older app), so the inviter could not compare.
    Unsupported,
}

/// The invite text as an event carries it. It holds the PSK of the new pairing, so its `Debug`
/// prints only the length and nothing reaches a log (AGENTS.md section 7.2, 7.6). On the wire and
/// in JSON it is the plain string.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct InviteText(pub String);

impl std::fmt::Debug for InviteText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "InviteText(<{} bytes>)", self.0.len())
    }
}

impl WireWord for InviteRefusal {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "no_more_changes" => Some(InviteRefusal::NoMoreChanges),
            "busy" => Some(InviteRefusal::Busy),
            "full" => Some(InviteRefusal::Full),
            "unavailable" => Some(InviteRefusal::Unavailable),
            "burned" => Some(InviteRefusal::Burned),
            "expired" => Some(InviteRefusal::Expired),
            "unnamed" => Some(InviteRefusal::Unnamed),
            "unsupported" => Some(InviteRefusal::Unsupported),
            _ => None,
        }
    }
}

impl InviteRefusal {
    pub(super) fn word(self) -> &'static str {
        match self {
            InviteRefusal::NoMoreChanges => "no_more_changes",
            InviteRefusal::Busy => "busy",
            InviteRefusal::Full => "full",
            InviteRefusal::Unavailable => "unavailable",
            InviteRefusal::Burned => "burned",
            InviteRefusal::Expired => "expired",
            InviteRefusal::Unnamed => "unnamed",
            InviteRefusal::Unsupported => "unsupported",
        }
    }
}
