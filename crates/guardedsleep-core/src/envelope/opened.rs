//! The results of opening an envelope.

use zeroize::Zeroizing;

use super::session_id::SessionId;
use super::wire::MessageClass;
use super::{CHALLENGE_LEN, NONCE_LEN};
use crate::protocol::Role;

/// The `here` the caller should send in answer to an opened envelope (see
/// [`super::SessionState::seal_reply`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Reply {
    /// Becomes the `recipient_session`.
    pub to: SessionId,
    /// A challenge for the peer to echo (zeros: none).
    pub challenge: [u8; CHALLENGE_LEN],
    /// The peer's challenge to echo back (zeros: none).
    pub echo: [u8; CHALLENGE_LEN],
}

impl std::fmt::Debug for Reply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Reply(..)")
    }
}

/// An envelope that authenticated and passed the session checks.
#[derive(Clone, PartialEq, Eq)]
pub struct Opened {
    pub id: [u8; NONCE_LEN],
    pub role: Role,
    pub class: MessageClass,
    pub sender_session: SessionId,
    pub recipient_session: SessionId,
    pub seq: u32,
    pub message: Zeroizing<Vec<u8>>,
    /// The sender's session became the peer's confirmed current session with this envelope.
    pub confirmed: bool,
    /// A `here` to send in answer, if the budget allows one.
    pub reply: Option<Reply>,
}

// The plaintext message stays out of any log.
impl std::fmt::Debug for Opened {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Opened")
            .field("class", &self.class)
            .field("role", &self.role)
            .field("seq", &self.seq)
            .field("confirmed", &self.confirmed)
            .field("message_len", &self.message.len())
            .finish_non_exhaustive()
    }
}
