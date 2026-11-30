//! Identifiers and the clock unit the platform hands to the relay.

use std::ops::Range;

/// Monotonic milliseconds supplied by the caller.
pub type Millis = u64;

/// Handle for one socket, chosen by the platform. Never reuse an id while the relay may still know
/// it (the relay forgets it on `Close` or `on_close`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConnId(pub u64);

/// Opaque rate-limit key of a client, e.g. a hash of its IP address. The relay only compares it
/// and never logs it (AGENTS.md section 7: no IPs in logs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClientKey(pub u128);

/// Character ranges of the five groups of a UUID in its 32-digit hex form.
const UUID_GROUPS: [Range<usize>; 5] = [0..8, 8..12, 12..16, 16..20, 20..32];

/// The id the relay hands to a member when it joins; opaque to the clients.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ClientId(String);

impl ClientId {
    /// Formats 16 random bytes as an RFC 9562 version 4 / variant 1 UUID; the web client treats
    /// the id as opaque.
    pub(super) fn from_random(mut bytes: [u8; 16]) -> Self {
        if let Some(v) = bytes.get_mut(6) {
            *v = (*v & 0x0f) | 0x40;
        }
        if let Some(v) = bytes.get_mut(8) {
            *v = (*v & 0x3f) | 0x80;
        }
        let hex: String = bytes.iter().map(|x| format!("{x:02x}")).collect();
        let groups: Vec<&str> = UUID_GROUPS
            .iter()
            .map(|range| hex.get(range.clone()).unwrap_or_default())
            .collect();
        Self(groups.join("-"))
    }

    /// An id a client named as the target of a signal; it may match no member.
    pub(super) fn named(id: String) -> Self {
        Self(id)
    }

    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_client_id_is_a_version_4_uuid() {
        assert_eq!(
            ClientId::from_random([0xff; 16]).as_str(),
            "ffffffff-ffff-4fff-bfff-ffffffffffff"
        );
    }
}
