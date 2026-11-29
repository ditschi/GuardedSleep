//! Sealing with a caller-chosen nonce: conformance vectors, fuzzing and tests only. A release
//! build has no such function, so no caller can reuse a nonce under the long-lived key.

// aihealth: disable=excess_arguments -- seal_raw_plaintext keeps the five-argument signature that the fuzz target envelope_open calls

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

/// Seals an arbitrary plaintext of exactly the class's bucket size (fuzzing: reaches the plaintext
/// parser and the session logic with fields no honest sender produces).
pub fn seal_raw_plaintext(
    key: &SecretKey,
    role: Role,
    class: MessageClass,
    plaintext: &[u8],
    nonce: [u8; NONCE_LEN],
) -> Result<Sealed, SealError> {
    if plaintext.len() != class.bucket() {
        return Err(SealError::Oversized);
    }
    let head = Head {
        role,
        class,
        nonce: Nonce(nonce),
    };
    encrypt_plaintext(key, head, plaintext)
}
