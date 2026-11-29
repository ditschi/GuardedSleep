//! Sealing a frame and decrypting a parsed header: the AEAD step of the envelope.

use chacha20poly1305::XNonce;
use chacha20poly1305::aead::{Aead, Payload};
use zeroize::Zeroizing;

use super::errors::SealError;
use super::keys::{SecretKey, cipher};
use super::parse::Header;
use super::pin::pin_tag;
use super::units::Nonce;
use super::wire::{Frame, Head, associated_data, role_code};
use super::{NO_PARENT_TAG, NONCE_LEN, PLAINTEXT_TAIL_LEN, VERSION};

/// A sealed envelope and its id (the nonce), which a resend reuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    pub id: [u8; NONCE_LEN],
    pub bytes: Vec<u8>,
}

/// Lays out the plaintext of `frame` around `message`: the fields, zero padding up to the bucket
/// and, in the last bytes, the pin tag.
fn build_plaintext(
    frame: &Frame,
    message: &[u8],
    nonce: Nonce,
) -> Result<Zeroizing<Vec<u8>>, SealError> {
    let class = frame.class;
    if message.len() > class.max_message() {
        return Err(SealError::Oversized);
    }
    let len = u16::try_from(message.len()).map_err(|_| SealError::Oversized)?;
    let mut plain = Zeroizing::new(Vec::with_capacity(class.bucket()));
    plain.extend_from_slice(frame.recipient.as_bytes());
    plain.extend_from_slice(frame.sender.as_bytes());
    plain.extend_from_slice(&frame.seq.to_be_bytes());
    plain.extend_from_slice(&len.to_be_bytes());
    plain.extend_from_slice(&frame.challenge);
    plain.extend_from_slice(&frame.echo);
    plain.extend_from_slice(message);
    plain.resize(class.bucket() - PLAINTEXT_TAIL_LEN, 0);
    let ad = associated_data(frame.role, class);
    let tag = frame
        .tag_key
        .map_or(NO_PARENT_TAG, |k| pin_tag(&k, &nonce.0, &ad, &plain));
    plain.extend_from_slice(&tag);
    Ok(plain)
}

pub(super) fn seal_frame(
    key: &SecretKey,
    frame: &Frame,
    message: &[u8],
    nonce: Nonce,
) -> Result<Sealed, SealError> {
    let plain = build_plaintext(frame, message, nonce)?;
    let head = Head {
        role: frame.role,
        class: frame.class,
        nonce,
    };
    encrypt_plaintext(key, head, &plain)
}

/// Encrypts a full-bucket plaintext under the header's role, class and nonce.
pub(super) fn encrypt_plaintext(
    key: &SecretKey,
    head: Head,
    plain: &[u8],
) -> Result<Sealed, SealError> {
    let Head { role, class, nonce } = head;
    let ad = associated_data(role, class);
    let ct = cipher(key)
        .encrypt(
            &XNonce::from(nonce.0),
            Payload {
                msg: plain,
                aad: &ad,
            },
        )
        .map_err(|_| SealError::Crypto)?;
    let mut bytes = Vec::with_capacity(class.wire_len());
    bytes.push(VERSION);
    bytes.push(role_code(role));
    bytes.push(class.code());
    bytes.extend_from_slice(&nonce.0);
    bytes.extend_from_slice(&ct);
    Ok(Sealed { id: nonce.0, bytes })
}

/// Decrypts the ciphertext of a parsed header; `None` when it does not authenticate.
pub(super) fn decrypt(key: &SecretKey, header: &Header<'_>) -> Option<Zeroizing<Vec<u8>>> {
    let Head { role, class, nonce } = header.head;
    let ad = associated_data(role, class);
    let plain = cipher(key)
        .decrypt(
            &XNonce::from(nonce.0),
            Payload {
                msg: header.ciphertext,
                aad: &ad,
            },
        )
        .ok()?;
    Some(Zeroizing::new(plain))
}
