//! The secret that pins the first verified parent device to the baby unit.

use super::hex::{hex, hex_digit};

/// Length of the parent secret (`alpha-connection-model` design section 4).
pub const PARENT_SECRET_LEN: usize = 32;

/// The secret that pins the first verified parent device to the baby unit. It travels only over a
/// verified DTLS DataChannel and is persisted by the platforms like the PSK. `Debug` is redacted;
/// the JSON form is 64 lowercase hex characters (config and the explicit `parent_pinned` event).
///
/// The struct has no `Drop`: UniFFI's record glue moves the field out. The core wipes its own copy
/// (`SecretBytes` in `link`) and the config copy; a copy the platform holds is the platform's to
/// wipe.
#[derive(Clone, PartialEq, Eq)]
pub struct ParentSecret {
    pub bytes: Vec<u8>,
}

impl std::fmt::Debug for ParentSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ParentSecret(<redacted>)")
    }
}

impl serde::Serialize for ParentSecret {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        // The hex text is the secret too: wipe it when done.
        let text = zeroize::Zeroizing::new(hex(&self.bytes));
        s.serialize_str(&text)
    }
}

impl<'de> serde::Deserialize<'de> for ParentSecret {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let text = zeroize::Zeroizing::new(String::deserialize(d)?);
        if text.len() != PARENT_SECRET_LEN * 2 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(D::Error::custom("parent secret must be 64 hex characters"));
        }
        let bytes = text
            .as_bytes()
            .chunks(2)
            .map(|pair| match pair {
                [hi, lo] => hex_digit(*hi)
                    .zip(hex_digit(*lo))
                    .map(|(h, l)| (h << 4) | l)
                    .ok_or_else(|| D::Error::custom("parent secret must be hex")),
                _ => Err(D::Error::custom("parent secret must be hex")),
            })
            .collect::<Result<Vec<u8>, _>>()?;
        Ok(Self { bytes })
    }
}
