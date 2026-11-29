//! The pin tag: a keyed tag over a whole envelope that proves a sender holds the parent secret.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use super::{NO_PARENT_TAG, NONCE_LEN, PARENT_TAG_LEN};
use crate::pairing::{PinPurpose, pin_subkey};
use crate::protocol::Role;

/// A subkey of the parent secret that tags envelopes (`PinPurpose::ParentTag` or `BabyTag`).
/// Wiped by its holder; never printed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TagKey(pub [u8; 32]);

impl std::fmt::Debug for TagKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TagKey(<redacted>)")
    }
}

/// The pin tag of one envelope: `HMAC-SHA256(tag_key, nonce ‖ associated data ‖ plaintext before
/// the tag)[0..16]`. Binding the whole envelope (not just the nonce) means that a PSK holder who
/// re-seals a different message under a genuine nonce cannot reuse the genuine tag.
pub fn pin_tag(
    key: &TagKey,
    nonce: &[u8; NONCE_LEN],
    ad: &[u8],
    body: &[u8],
) -> [u8; PARENT_TAG_LEN] {
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(&key.0) else {
        return NO_PARENT_TAG;
    };
    mac.update(nonce);
    mac.update(ad);
    mac.update(body);
    let full = mac.finalize().into_bytes();
    let mut tag = NO_PARENT_TAG;
    for (slot, byte) in tag.iter_mut().zip(full.iter()) {
        *slot = *byte;
    }
    tag
}

/// The pin tag keys of one device: ours tags every envelope we seal, the peer's is checked on
/// envelopes of the peer role once the device requires it.
pub(super) struct PinTags {
    own: Option<TagKey>,
    peer: Option<TagKey>,
    require_peer: bool,
}

impl PinTags {
    pub(super) fn none() -> Self {
        Self {
            own: None,
            peer: None,
            require_peer: false,
        }
    }

    /// Derives both keys from the parent secret for a device of `role`; a secret of the wrong
    /// length clears them.
    pub(super) fn set(&mut self, role: Role, secret: Option<&[u8]>, require_peer: bool) {
        let (own, peer) = match role {
            Role::Parent => (PinPurpose::ParentTag, PinPurpose::BabyTag),
            Role::Baby => (PinPurpose::BabyTag, PinPurpose::ParentTag),
        };
        let key = |p| secret.and_then(|s| pin_subkey(s, p)).map(TagKey);
        self.own = key(own);
        self.peer = key(peer);
        self.require_peer = require_peer && self.peer.is_some();
    }

    pub(super) fn has_own(&self) -> bool {
        self.own.is_some()
    }

    pub(super) fn requires_peer(&self) -> bool {
        self.require_peer
    }

    /// The key that tags what we seal.
    pub(super) fn own_key(&self) -> Option<TagKey> {
        self.own
    }

    /// The key the peer's tag is checked with, once the device requires one.
    pub(super) fn required_peer_key(&self) -> Option<&TagKey> {
        self.peer.as_ref().filter(|_| self.require_peer)
    }
}
