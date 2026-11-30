//! What an invite carries.

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::PSK_LEN;
use crate::mailbox::MailboxKind;

/// One mailbox of an invite: its kind and the URL the platform opens (`wss://host[:port][/path]` for a relay, `ws://ip:port` for a LAN mailbox).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct InviteMailbox {
    pub kind: MailboxKind,
    pub url: String,
}

/// A parsed invite. The PSK is wiped on drop and never printed (`Debug` is redacted).
#[derive(Clone)]
pub struct Invite {
    pub(super) psk: Zeroizing<[u8; PSK_LEN]>,
    pub mailboxes: Vec<InviteMailbox>,
    pub expires_at_epoch_s: u64,
}

impl Invite {
    /// The raw pairing key. Never log it or put it into an Intent, Bundle or URL.
    pub fn psk(&self) -> &[u8; PSK_LEN] {
        &self.psk
    }
}

impl PartialEq for Invite {
    fn eq(&self, other: &Self) -> bool {
        *self.psk == *other.psk
            && self.mailboxes == other.mailboxes
            && self.expires_at_epoch_s == other.expires_at_epoch_s
    }
}

impl Eq for Invite {}

impl std::fmt::Debug for Invite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Invite")
            .field("psk", &"..")
            .field("mailboxes", &self.mailboxes)
            .field("expires_at_epoch_s", &self.expires_at_epoch_s)
            .finish()
    }
}
