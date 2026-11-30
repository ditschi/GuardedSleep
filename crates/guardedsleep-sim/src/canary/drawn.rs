//! The canaries a run draws at run time: the parent secret with its subkeys, the `parent_pin`
//! message and issued TURN credentials.

use guardedsleep_core::pairing::{PinPurpose, pin_subkey};

use super::{Canary, CanarySet};

const PIN_SUBKEYS: [(&str, PinPurpose); 4] = [
    ("parent_subkey_parent_tag", PinPurpose::ParentTag),
    ("parent_subkey_baby_tag", PinPurpose::BabyTag),
    ("parent_subkey_parent_proof", PinPurpose::ParentProof),
    ("parent_subkey_baby_proof", PinPurpose::BabyProof),
];

impl CanarySet {
    /// The parent secret and its four HKDF subkeys. Drawn at run time by the parent's core, so the
    /// simulation calls this when the `parent_pinned` event comes out of the first pairing.
    pub fn add_parent_secret(&mut self, secret: &[u8]) {
        self.add(Canary::secret("parent_secret", secret));
        // The hex text is what `ParentPinned` serializes to; covered by the hex encoding above.
        for (name, purpose) in PIN_SUBKEYS {
            if let Some(key) = pin_subkey(secret, purpose) {
                self.add(Canary::secret(name, &key));
            }
        }
    }

    /// The `parent_pin` DataChannel message text (it carries the secret and the device name).
    pub fn add_pin_message(&mut self, text: &str) {
        self.add(Canary::text("parent_pin_message", text));
    }

    /// An issued TURN credential. Every one is its own canary (the first keeps the plain name), so
    /// a renewed credential is covered as well as the first.
    pub fn add_turn_password(&mut self, password: &str) {
        let n = self
            .canaries
            .iter()
            .filter(|c| c.name.starts_with("turn_password"))
            .count();
        let name = if n == 0 {
            "turn_password".to_owned()
        } else {
            format!("turn_password_{n}")
        };
        self.add(Canary::text(&name, password));
    }
}
