//! One canary: a named value and the needles that find it.

use super::encodings::{self, Needle};

#[derive(Debug, Clone)]
pub struct Canary {
    pub name: String,
    /// The value legitimately travels on the wire (room id in a `hello`, SDP in an offer), so it is
    /// only forbidden in log text, not in the wire payloads the simulation hands to the platform.
    pub wire_ok: bool,
    /// The raw bytes of a binary secret, kept for the alignment self-check.
    pub(super) secret: Option<Vec<u8>>,
    pub(super) needles: Vec<Needle>,
}

impl Canary {
    /// A binary secret, searched in every encoding.
    pub(super) fn secret(name: &str, bytes: &[u8]) -> Canary {
        Canary::searched(name, false, bytes)
    }

    /// A textual secret (searched as its UTF-8 bytes, in every encoding of those bytes).
    pub(super) fn text(name: &str, text: &str) -> Canary {
        Canary::secret(name, text.as_bytes())
    }

    /// Like [`Canary::secret`] for a value that is allowed on the wire.
    pub(super) fn wire_value(name: &str, bytes: &[u8]) -> Canary {
        Canary::searched(name, true, bytes)
    }

    fn searched(name: &str, wire_ok: bool, bytes: &[u8]) -> Canary {
        Canary {
            name: name.to_owned(),
            wire_ok,
            secret: Some(bytes.to_vec()),
            needles: encodings::needles_for(bytes),
        }
    }
}
