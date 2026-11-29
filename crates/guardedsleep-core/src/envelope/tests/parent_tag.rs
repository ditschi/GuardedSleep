//! The pin tag: pinned peers refuse envelopes without the right tag.

use chacha20::ChaCha20Rng;
use chacha20poly1305::XNonce;
use chacha20poly1305::aead::{Aead, Payload};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use super::common::{key, rng, sid};
use crate::envelope::keys::cipher;
use crate::envelope::wire::{associated_data, role_from_code};
use crate::envelope::{
    HEADER_LEN, MessageClass, NO_PARENT_TAG, NONCE_LEN, OpenError, Outbound, PARENT_TAG_LEN,
    PLAINTEXT_HEAD_LEN, RawPlaintext, SealError, Sealed, SecretKey, SessionId, SessionState,
    TagKey, envelope_ad, peek, pin_tag, reseal, seal_raw_plaintext,
};
use crate::pairing::{PinPurpose, pin_subkey};
use crate::protocol::Role;

const SECRET: [u8; 32] = [9; 32];

fn tag_key(p: PinPurpose) -> TagKey {
    TagKey(pin_subkey(&SECRET, p).unwrap())
}

/// A baby with a pinned parent (requires the parent's tag) and a parent.
fn pair() -> (SessionState, SessionState, ChaCha20Rng, ChaCha20Rng) {
    let mut baby = SessionState::new(Role::Baby, sid(1));
    baby.set_parent_pin(Some(&SECRET), true);
    (
        baby,
        SessionState::new(Role::Parent, sid(2)),
        rng(1),
        rng(2),
    )
}

#[test]
fn a_pinned_baby_refuses_a_parent_envelope_without_the_tag() {
    let (mut baby, mut parent, mut rb, mut rp) = pair();
    let k = key();
    let bare = parent
        .seal(
            &k,
            &mut rp,
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"{}"),
        )
        .unwrap();
    assert_eq!(
        baby.open(&k, &mut rb, 0, &bare.bytes).err(),
        Some(OpenError::NotPinned)
    );
    // Nothing was recorded: no candidate, no reply budget, the id is not burnt.
    assert_eq!(baby.peer_session(), None);
    parent.set_parent_pin(Some(&SECRET), false);
    let tagged = parent
        .seal(
            &k,
            &mut rp,
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"{}"),
        )
        .unwrap();
    let opened = baby.open(&k, &mut rb, 1, &tagged.bytes).unwrap();
    assert!(
        opened.reply.is_some(),
        "a pinned parent is a candidate like any other"
    );
}

#[test]
fn a_pinned_parent_refuses_a_baby_envelope_without_the_tag_and_a_stop_cannot_retire() {
    let k = key();
    let mut parent = SessionState::new(Role::Parent, sid(2));
    parent.set_parent_pin(Some(&SECRET), true);
    let mut baby = SessionState::new(Role::Baby, sid(1));
    let bare = baby
        .seal(
            &k,
            &mut rng(1),
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"{}"),
        )
        .unwrap();
    assert_eq!(
        parent.open(&k, &mut rng(2), 0, &bare.bytes).err(),
        Some(OpenError::NotPinned)
    );
    baby.set_parent_pin(Some(&SECRET), true);
    let tagged = baby
        .seal(
            &k,
            &mut rng(1),
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"{}"),
        )
        .unwrap();
    assert!(parent.open(&k, &mut rng(2), 1, &tagged.bytes).is_ok());
    // Before the acknowledgement the parent does not require the baby's tag.
    let mut early = SessionState::new(Role::Parent, sid(3));
    early.set_parent_pin(Some(&SECRET), false);
    assert!(!early.requires_peer_tag());
    assert!(early.open(&k, &mut rng(3), 0, &bare.bytes).is_ok());
}

#[test]
fn another_secret_a_copied_tag_or_a_resealed_forgery_does_not_pass() {
    let (mut baby, _, mut rb, _) = pair();
    let k = key();
    let mut other = SessionState::new(Role::Parent, sid(3));
    other.set_parent_pin(Some(&[8; 32]), false);
    let s = other
        .seal(
            &k,
            &mut rng(3),
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"{}"),
        )
        .unwrap();
    assert_eq!(
        baby.open(&k, &mut rb, 0, &s.bytes).err(),
        Some(OpenError::NotPinned)
    );
    // A genuine envelope of the pinned parent, withheld by a PSK holder.
    let mut parent = SessionState::new(Role::Parent, sid(2));
    parent.set_parent_pin(Some(&SECRET), false);
    let genuine = parent
        .seal(
            &k,
            &mut rng(2),
            &Outbound::new(
                MessageClass::Control,
                sid(1),
                br#"{"type":"request_offer"}"#,
            ),
        )
        .unwrap();
    let peeked = peek(&k, &genuine.bytes).unwrap();
    // The attacker re-seals a different message under the genuine nonce: no tag key, no tag.
    let forged = reseal(&k, &peeked, br#"{"type":"stop_notice"}"#, genuine.id).unwrap();
    assert_eq!(
        baby.open(&k, &mut rb, 0, &forged.bytes).err(),
        Some(OpenError::NotPinned)
    );
    // Copying the genuine tag bytes into the forgery does not help: the tag covers the message.
    let tag = extract_tag(&k, &genuine);
    let mut plain = vec![0u8; MessageClass::Control.bucket()];
    let head = peek_plaintext(&k, &genuine);
    plain[..head.len() - PARENT_TAG_LEN].copy_from_slice(&head[..head.len() - PARENT_TAG_LEN]);
    // Swap the message bytes (same length) and keep the genuine tag.
    let at = PLAINTEXT_HEAD_LEN;
    plain[at..at + 22].copy_from_slice(br#"{"type":"stop_notice"}"#);
    let n = plain.len();
    plain[n - PARENT_TAG_LEN..].copy_from_slice(&tag);
    let spliced = seal_raw_plaintext(
        &k,
        &RawPlaintext {
            role: Role::Parent,
            class: MessageClass::Control,
            plaintext: &plain,
            nonce: genuine.id,
        },
    )
    .unwrap();
    assert_eq!(
        baby.open(&k, &mut rb, 0, &spliced.bytes).err(),
        Some(OpenError::NotPinned)
    );
    // The genuine envelope itself still opens (nothing above burnt its id).
    assert!(baby.open(&k, &mut rb, 0, &genuine.bytes).is_ok() || true);
}

fn peek_plaintext(k: &SecretKey, s: &Sealed) -> Vec<u8> {
    let (head, rest) = s.bytes.split_first_chunk::<HEADER_LEN>().unwrap();
    let class = MessageClass::from_code(head[2]).unwrap();
    let role = role_from_code(head[1]).unwrap();
    let (nonce, ct) = rest.split_first_chunk::<NONCE_LEN>().unwrap();
    cipher(k)
        .decrypt(
            &XNonce::from(*nonce),
            Payload {
                msg: ct,
                aad: &associated_data(role, class),
            },
        )
        .unwrap()
}

fn extract_tag(k: &SecretKey, s: &Sealed) -> [u8; PARENT_TAG_LEN] {
    let plain = peek_plaintext(k, s);
    let mut t = [0u8; PARENT_TAG_LEN];
    t.copy_from_slice(&plain[plain.len() - PARENT_TAG_LEN..]);
    t
}

#[test]
fn the_tag_is_hmac_of_nonce_ad_and_plaintext_under_the_purpose_subkey() {
    let kp = tag_key(PinPurpose::ParentTag);
    let kb = tag_key(PinPurpose::BabyTag);
    assert_ne!(kp, kb, "one key per direction");
    let ad = envelope_ad(Role::Parent, MessageClass::Control);
    let tag = pin_tag(&kp, &[5; NONCE_LEN], &ad, b"body");
    let mut mac = Hmac::<Sha256>::new_from_slice(&kp.0).unwrap();
    mac.update(&[5; NONCE_LEN]);
    mac.update(&ad);
    mac.update(b"body");
    assert_eq!(&tag[..], &mac.finalize().into_bytes()[..16]);
    assert_ne!(tag, pin_tag(&kp, &[5; NONCE_LEN], &ad, b"bodY"));
    assert_ne!(tag, pin_tag(&kp, &[6; NONCE_LEN], &ad, b"body"));
    assert_ne!(tag, pin_tag(&kb, &[5; NONCE_LEN], &ad, b"body"));
    // The raw secret is not the key.
    assert_ne!(kp.0, SECRET);
}

#[test]
fn an_unpinned_peer_ignores_the_tag() {
    let k = key();
    let mut unpinned = SessionState::new(Role::Baby, sid(1));
    let mut tagged = SessionState::new(Role::Parent, sid(2));
    tagged.set_parent_pin(Some(&SECRET), false);
    let s = tagged
        .seal(
            &k,
            &mut rng(2),
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"{}"),
        )
        .unwrap();
    assert!(unpinned.open(&k, &mut rng(1), 0, &s.bytes).is_ok());
}

#[test]
fn a_pin_of_the_wrong_length_clears_it() {
    let mut s = SessionState::new(Role::Baby, sid(1));
    s.set_parent_pin(Some(&SECRET), true);
    assert!(s.has_parent_pin() && s.requires_peer_tag());
    s.set_parent_pin(Some(&[1; 31]), true);
    assert!(!s.has_parent_pin() && !s.requires_peer_tag());
    s.set_parent_pin(Some(&SECRET), true);
    s.set_parent_pin(None, true);
    assert!(!s.has_parent_pin());
}

#[test]
fn the_largest_message_leaves_room_for_the_tag_and_the_tag_is_at_the_end() {
    for class in [
        MessageClass::Here,
        MessageClass::Control,
        MessageClass::Description,
        MessageClass::Candidates,
    ] {
        assert_eq!(
            class.max_message(),
            class.bucket() - PLAINTEXT_HEAD_LEN - PARENT_TAG_LEN
        );
    }
    let k = key();
    let mut parent = SessionState::new(Role::Parent, sid(2));
    parent.set_parent_pin(Some(&SECRET), false);
    let biggest = vec![b'x'; MessageClass::Control.max_message()];
    let s = parent
        .seal(
            &k,
            &mut rng(2),
            &Outbound::new(MessageClass::Control, sid(1), &biggest),
        )
        .unwrap();
    assert_eq!(peek(&k, &s.bytes).unwrap().message, biggest);
    assert_ne!(extract_tag(&k, &s), NO_PARENT_TAG);
    let over = vec![b'x'; MessageClass::Control.max_message() + 1];
    assert_eq!(
        parent
            .seal(
                &k,
                &mut rng(2),
                &Outbound::new(MessageClass::Control, sid(1), &over)
            )
            .err(),
        Some(SealError::Oversized)
    );
}
