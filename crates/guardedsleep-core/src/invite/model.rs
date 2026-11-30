//! What an invite carries.

use zeroize::Zeroizing;

use super::{InviteMailbox, PSK_LEN};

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
