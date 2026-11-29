//! The parent secret as the link holds it.

use zeroize::Zeroize;

use crate::pairing::{PARENT_SECRET_LEN, ParentSecret};

/// The parent secret inside the core: wiped on drop, never printed, compared in constant time.
pub(super) struct SecretBytes(pub(super) [u8; PARENT_SECRET_LEN]);

impl SecretBytes {
    pub(super) fn from_slice(bytes: &[u8]) -> Option<Self> {
        <[u8; PARENT_SECRET_LEN]>::try_from(bytes).ok().map(Self)
    }

    pub(super) fn to_parent_secret(&self) -> ParentSecret {
        ParentSecret {
            bytes: self.0.to_vec(),
        }
    }

    pub(super) fn same(&self, other: &[u8]) -> bool {
        other.len() == self.0.len()
            && self
                .0
                .iter()
                .zip(other)
                .fold(0u8, |acc, (a, b)| acc | (a ^ b))
                == 0
    }
}

impl Clone for SecretBytes {
    fn clone(&self) -> Self {
        Self(self.0)
    }
}

impl Drop for SecretBytes {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}
