//! Sealing: the next sequence number, a fresh nonce and the pin tag around one message.

use chacha20::rand_core::Rng;

use super::errors::SealError;
use super::keys::SecretKey;
use super::opened::Reply;
use super::seal::{Sealed, seal_frame};
use super::session::SessionState;
use super::session_id::SessionId;
use super::units::{Challenge, Nonce};
use super::wire::{Frame, MessageClass};

/// A message to seal for a recipient session.
#[derive(Clone, Copy)]
pub struct Outbound<'a> {
    pub class: MessageClass,
    /// [`SessionId::NONE`] for a first `here`.
    pub recipient: SessionId,
    pub message: &'a [u8],
}

// The plaintext message stays out of any log, as for `Opened`.
impl std::fmt::Debug for Outbound<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Outbound")
            .field("class", &self.class)
            .field("recipient", &self.recipient)
            .field("message_len", &self.message.len())
            .finish()
    }
}

impl<'a> Outbound<'a> {
    pub fn new(class: MessageClass, recipient: SessionId, message: &'a [u8]) -> Self {
        Self {
            class,
            recipient,
            message,
        }
    }
}

/// One message on its way out, with the challenge fields of a `here`.
struct Outgoing<'a> {
    class: MessageClass,
    recipient: SessionId,
    challenge: Challenge,
    echo: Challenge,
    message: &'a [u8],
}

impl SessionState {
    fn seal_inner<R: Rng>(
        &mut self,
        key: &SecretKey,
        rng: &mut R,
        out: Outgoing<'_>,
    ) -> Result<Sealed, SealError> {
        if out.message.len() > out.class.max_message() {
            return Err(SealError::Oversized);
        }
        let seq = self.next_seq.ok_or(SealError::SeqExhausted)?;
        let nonce = Nonce::random(rng);
        // The parent tags everything it sends once it holds a secret; the tag is bound to this
        // envelope's nonce, so it cannot be copied onto another envelope.
        let frame = Frame {
            role: self.id.role,
            class: out.class,
            recipient: out.recipient,
            sender: self.id.session,
            seq,
            challenge: out.challenge.0,
            echo: out.echo.0,
            tag_key: self.pins.own_key(),
        };
        let sealed = seal_frame(key, &frame, out.message, nonce)?;
        self.next_seq = seq.checked_add(1);
        Ok(sealed)
    }

    /// Seals a message to `recipient` with a nonce from the CSPRNG and the next sequence number.
    /// A first `here` uses [`SessionId::NONE`]; answers to a peer's `here` use [`Self::seal_reply`].
    pub fn seal<R: Rng>(
        &mut self,
        key: &SecretKey,
        rng: &mut R,
        out: &Outbound<'_>,
    ) -> Result<Sealed, SealError> {
        let out = Outgoing {
            class: out.class,
            recipient: out.recipient,
            challenge: Challenge::NONE,
            echo: Challenge::NONE,
            message: out.message,
        };
        self.seal_inner(key, rng, out)
    }

    /// Seals a message to the peer's confirmed session.
    pub fn seal_to_peer<R: Rng>(
        &mut self,
        key: &SecretKey,
        rng: &mut R,
        class: MessageClass,
        message: &[u8],
    ) -> Result<Sealed, SealError> {
        let peer = self.peer_session().ok_or(SealError::NoPeerSession)?;
        self.seal(key, rng, &Outbound::new(class, peer, message))
    }

    /// Seals the `here` that [`super::Opened::reply`] asked for.
    pub fn seal_reply<R: Rng>(
        &mut self,
        key: &SecretKey,
        rng: &mut R,
        reply: &Reply,
        message: &[u8],
    ) -> Result<Sealed, SealError> {
        let out = Outgoing {
            class: MessageClass::Here,
            recipient: reply.to,
            challenge: Challenge(reply.challenge),
            echo: Challenge(reply.echo),
            message,
        };
        self.seal_inner(key, rng, out)
    }
}
