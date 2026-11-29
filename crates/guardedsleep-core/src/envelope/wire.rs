//! Message classes, session ids, the associated data and the plaintext layout.

use super::pin::TagKey;
use super::session_id::SessionId;
use super::units::Nonce;
use super::{
    AD_PREFIX, BUCKET_1K, BUCKET_4K, BUCKET_8K, CHALLENGE_LEN, HEADER_LEN, NONCE_LEN,
    PLAINTEXT_HEAD_LEN, PLAINTEXT_TAIL_LEN, TAG_LEN,
};
use crate::protocol::Role;

/// What an envelope carries. Authenticated in the clear header; fixes the padded size, so all
/// messages of a class have the same length. `Here` and `Control` share a size, so they cannot be
/// told apart by length. Task 3.2 checked the buckets against real browser messages (Chrome 152:
/// an offer is 1.9 to 2.5 KB, one ICE candidate about 250 bytes); everything fits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MessageClass {
    /// Presence: role, session nonce, capability flags.
    Here,
    /// Small control messages: `request_offer`, `stop`.
    Control,
    /// An SDP offer or answer.
    Description,
    /// A bundle of ICE candidates.
    Candidates,
}

impl MessageClass {
    pub fn code(self) -> u8 {
        match self {
            MessageClass::Here => 1,
            MessageClass::Control => 2,
            MessageClass::Description => 3,
            MessageClass::Candidates => 4,
        }
    }

    pub fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            1 => MessageClass::Here,
            2 => MessageClass::Control,
            3 => MessageClass::Description,
            4 => MessageClass::Candidates,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            MessageClass::Here => "here",
            MessageClass::Control => "control",
            MessageClass::Description => "description",
            MessageClass::Candidates => "candidates",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [
            MessageClass::Here,
            MessageClass::Control,
            MessageClass::Description,
            MessageClass::Candidates,
        ]
        .into_iter()
        .find(|c| c.name() == name)
    }

    /// The padded plaintext size of this class.
    pub fn bucket(self) -> usize {
        match self {
            MessageClass::Here | MessageClass::Control => BUCKET_1K,
            MessageClass::Description => BUCKET_4K,
            MessageClass::Candidates => BUCKET_8K,
        }
    }

    /// The longest message this class can carry.
    pub fn max_message(self) -> usize {
        self.bucket() - PLAINTEXT_HEAD_LEN - PLAINTEXT_TAIL_LEN
    }

    /// Total envelope length on the wire.
    pub fn wire_len(self) -> usize {
        HEADER_LEN + NONCE_LEN + self.bucket() + TAG_LEN
    }
}

pub(super) fn role_code(role: Role) -> u8 {
    match role {
        Role::Baby => 0,
        Role::Parent => 1,
    }
}

pub(super) fn role_from_code(code: u8) -> Option<Role> {
    match code {
        0 => Some(Role::Baby),
        1 => Some(Role::Parent),
        _ => None,
    }
}

/// The associated data of an envelope header (`"gs-env/1" ‖ role ‖ class`).
pub fn envelope_ad(role: Role, class: MessageClass) -> Vec<u8> {
    associated_data(role, class).to_vec()
}

pub(super) fn associated_data(role: Role, class: MessageClass) -> [u8; AD_PREFIX.len() + 2] {
    let mut ad = [0u8; AD_PREFIX.len() + 2];
    let (prefix, tail) = ad.split_at_mut(AD_PREFIX.len());
    prefix.copy_from_slice(AD_PREFIX);
    if let [r, c] = tail {
        *r = role_code(role);
        *c = class.code();
    }
    ad
}

/// The authenticated fields around a message.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub role: Role,
    pub class: MessageClass,
    pub recipient: SessionId,
    pub sender: SessionId,
    pub seq: u32,
    /// `here` only: the challenge this message issues (zeros: none).
    pub challenge: [u8; CHALLENGE_LEN],
    /// `here` only: the challenge of the peer this message echoes (zeros: none).
    pub echo: [u8; CHALLENGE_LEN],
    /// The key of the pin tag this envelope carries (`None`: zeros). The tag is
    /// `HMAC(tag_key, nonce ‖ AD ‖ plaintext before the tag)[0..16]` and sits in the last bytes of
    /// the plaintext, so it costs no bucket, covers the whole envelope, and lets a pinned peer
    /// refuse any other sender of that role before looking at the message.
    pub tag_key: Option<TagKey>,
}

/// Who sends which class of envelope under which nonce: everything the associated data and the
/// header carry.
#[derive(Clone, Copy)]
pub(super) struct Head {
    pub(super) role: Role,
    pub(super) class: MessageClass,
    pub(super) nonce: Nonce,
}
