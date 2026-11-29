//! Sealing with a caller-chosen nonce: conformance vectors, fuzzing and tests only. A release
//! build has no such function, so no caller can reuse a nonce under the long-lived key.

use super::NONCE_LEN;
use super::errors::SealError;
use super::keys::SecretKey;
use super::seal::{Sealed, encrypt_plaintext, seal_frame};
use super::units::Nonce;
use super::wire::{Frame, Head, MessageClass};
use crate::protocol::Role;

/// Seals one message with an explicit nonce.
pub fn seal_with_nonce(
    key: &SecretKey,
    frame: &Frame,
    message: &[u8],
    nonce: [u8; NONCE_LEN],
) -> Result<Sealed, SealError> {
    seal_frame(key, frame, message, Nonce(nonce))
}

/// An arbitrary plaintext with the header fields it is sealed under.
#[derive(Debug, Clone, Copy)]
pub struct RawPlaintext<'a> {
    pub role: Role,
    pub class: MessageClass,
    /// Exactly the class's bucket size.
    pub plaintext: &'a [u8],
    pub nonce: [u8; NONCE_LEN],
}

/// Seals an arbitrary plaintext of exactly the class's bucket size (fuzzing: reaches the plaintext
/// parser and the session logic with fields no honest sender produces).
pub fn seal_raw_plaintext(key: &SecretKey, raw: &RawPlaintext<'_>) -> Result<Sealed, SealError> {
    if raw.plaintext.len() != raw.class.bucket() {
        return Err(SealError::Oversized);
    }
    let head = Head {
        role: raw.role,
        class: raw.class,
        nonce: Nonce(raw.nonce),
    };
    encrypt_plaintext(key, head, raw.plaintext)
}
