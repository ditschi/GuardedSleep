//! Parsing of untrusted bytes: the cleartext header and the decrypted plaintext.

use zeroize::Zeroizing;

use super::errors::OpenError;
use super::session_id::SessionId;
use super::units::{Challenge, Nonce, Seq};
use super::wire::{Head, MessageClass, role_from_code};
use super::{CHALLENGE_LEN, HEADER_LEN, NONCE_LEN, PARENT_TAG_LEN, VERSION};

/// The cleartext header of an envelope and the ciphertext behind it.
pub(super) struct Header<'a> {
    pub(super) head: Head,
    pub(super) ciphertext: &'a [u8],
}

/// Checks the format of `bytes`: version, role, class and the exact length of the class.
pub(super) fn parse_header(bytes: &[u8]) -> Result<Header<'_>, OpenError> {
    let (head, rest) = bytes
        .split_first_chunk::<HEADER_LEN>()
        .ok_or(OpenError::Malformed)?;
    let [version, role_b, class_b] = *head;
    if version != VERSION {
        return Err(OpenError::UnsupportedVersion);
    }
    let role = role_from_code(role_b).ok_or(OpenError::Malformed)?;
    let class = MessageClass::from_code(class_b).ok_or(OpenError::Malformed)?;
    if bytes.len() != class.wire_len() {
        return Err(OpenError::Malformed);
    }
    let (nonce, ciphertext) = rest
        .split_first_chunk::<NONCE_LEN>()
        .ok_or(OpenError::Malformed)?;
    Ok(Header {
        head: Head {
            role,
            class,
            nonce: Nonce(*nonce),
        },
        ciphertext,
    })
}

/// The fields of a decrypted plaintext.
pub(super) struct Parsed {
    pub(super) recipient: SessionId,
    pub(super) sender: SessionId,
    pub(super) seq: Seq,
    pub(super) challenge: Challenge,
    pub(super) echo: Challenge,
    pub(super) parent_tag: [u8; PARENT_TAG_LEN],
    pub(super) message: Zeroizing<Vec<u8>>,
}

pub(super) fn parse_plaintext(plain: &[u8], class: MessageClass) -> Option<Parsed> {
    if plain.len() != class.bucket() {
        return None;
    }
    // The tag occupies the last bytes; a message length that reaches into it is malformed.
    let (plain, tag) = plain.split_last_chunk::<PARENT_TAG_LEN>()?;
    let (recipient, rest) = plain.split_first_chunk::<16>()?;
    let (sender, rest) = rest.split_first_chunk::<16>()?;
    let (seq, rest) = rest.split_first_chunk::<4>()?;
    let (len, rest) = rest.split_first_chunk::<2>()?;
    let (challenge, rest) = rest.split_first_chunk::<CHALLENGE_LEN>()?;
    let (echo, rest) = rest.split_first_chunk::<CHALLENGE_LEN>()?;
    let len = usize::from(u16::from_be_bytes(*len));
    let message = Zeroizing::new(rest.get(..len)?.to_vec());
    Some(Parsed {
        recipient: SessionId::new(*recipient),
        sender: SessionId::new(*sender),
        seq: Seq(u32::from_be_bytes(*seq)),
        challenge: Challenge(*challenge),
        echo: Challenge(*echo),
        parent_tag: *tag,
        message,
    })
}
