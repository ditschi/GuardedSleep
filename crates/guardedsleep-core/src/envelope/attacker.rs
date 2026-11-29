//! An envelope as a PSK holder sitting in a mailbox reads it: no session state, no replay window.
//! Simulations and tests use it to play such an attacker (rewrite an SDP) and to record what a
//! device sent; a release build has no such function.

use super::NONCE_LEN;
use super::errors::SealError;
use super::keys::SecretKey;
use super::parse::{parse_header, parse_plaintext};
use super::seal::{Sealed, decrypt, seal_frame};
use super::units::Nonce;
use super::wire::Frame;

#[derive(Debug, Clone)]
pub struct Peeked {
    pub frame: Frame,
    pub message: Vec<u8>,
}

/// Decrypts `bytes` with the envelope key; `None` for anything that does not authenticate.
pub fn peek(key: &SecretKey, bytes: &[u8]) -> Option<Peeked> {
    let header = parse_header(bytes).ok()?;
    let plain = decrypt(key, &header)?;
    let p = parse_plaintext(&plain, header.head.class)?;
    Some(Peeked {
        frame: Frame {
            role: header.head.role,
            class: header.head.class,
            recipient: p.recipient,
            sender: p.sender,
            seq: p.seq.0,
            challenge: p.challenge.0,
            echo: p.echo.0,
            tag_key: None,
        },
        message: p.message.to_vec(),
    })
}

/// Seals `message` into the frame of `peeked` (same role, class, sessions and sequence number)
/// under a fresh `nonce`: the rewrite a PSK-holding intermediary can do.
pub fn reseal(
    key: &SecretKey,
    peeked: &Peeked,
    message: &[u8],
    nonce: [u8; NONCE_LEN],
) -> Result<Sealed, SealError> {
    seal_frame(key, &peeked.frame, message, Nonce(nonce))
}
