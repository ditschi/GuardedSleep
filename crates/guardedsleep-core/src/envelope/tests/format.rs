//! Key derivation, wire format, tamper and replay handling of single envelopes.

use proptest::prelude::*;
use sha2::Sha256;

use super::common::{PSK, Pair, key, rng};
use crate::envelope::{
    AD_PREFIX, BUCKET_1K, MessageClass, NONCE_LEN, OpenError, Outbound, PLAINTEXT_HEAD_LEN,
    PLAINTEXT_TAIL_LEN, Purpose, RawPlaintext, SealError, Sealed, SessionId, SessionState, TAG_LEN,
    VERSION, derive_key, seal_raw_plaintext,
};
use crate::protocol::Role;

#[test]
fn the_seal_key_depends_on_the_psk_and_needs_one() {
    let a = *derive_key(&PSK, Purpose::Seal).unwrap().as_bytes();
    let b = *derive_key(&[4; 32], Purpose::Seal).unwrap().as_bytes();
    assert_ne!(a, b);
    assert!(derive_key(&[], Purpose::Seal).is_none());
}

#[test]
fn the_seal_key_matches_an_independent_hkdf_computation() {
    // HKDF-SHA256(ikm = 32 x 0x03, salt = empty, info = "guardedsleep seal v1"), computed with
    // HMAC directly (extract, then one expand block) so the check does not rest on `hkdf`.
    use hmac::{Hmac, KeyInit, Mac};
    let mut ext = <Hmac<Sha256> as KeyInit>::new_from_slice(&[0u8; 32]).unwrap();
    ext.update(&PSK);
    let prk = ext.finalize().into_bytes();
    let mut exp = <Hmac<Sha256> as KeyInit>::new_from_slice(&prk).unwrap();
    exp.update(b"guardedsleep seal v1");
    exp.update(&[1]);
    let t1 = exp.finalize().into_bytes();
    assert_eq!(key().as_bytes().as_slice(), t1.as_slice());
}

#[test]
fn the_ad_string_follows_the_wire_version() {
    assert_eq!(AD_PREFIX, format!("gs-env/{VERSION}").as_bytes());
}

#[test]
fn debug_never_prints_key_material_or_plaintext() {
    let k = key();
    let text = format!("{k:?} {:?}", SessionId::new([0xAB; 16]));
    assert!(!text.contains("ab") && !text.contains("171"), "{text}");
    let mut p = Pair::confirmed();
    let s = p.baby_sends(MessageClass::Control, b"top-secret-sdp");
    let o = p.parent_opens(&s).unwrap();
    assert!(!format!("{o:?}").contains("top-secret"));
}

#[test]
fn every_class_has_one_wire_length() {
    let k = key();
    let mut r = rng(4);
    let mut s = SessionState::new(Role::Baby, SessionId::random(&mut r));
    for class in [
        MessageClass::Here,
        MessageClass::Control,
        MessageClass::Description,
        MessageClass::Candidates,
    ] {
        for len in [0, 1, class.max_message()] {
            let m = vec![b'x'; len];
            let sealed = s
                .seal(&k, &mut r, &Outbound::new(class, SessionId::NONE, &m))
                .unwrap();
            assert_eq!(sealed.bytes.len(), class.wire_len());
        }
        let too_big = vec![0u8; class.max_message() + 1];
        assert_eq!(
            s.seal(&k, &mut r, &Outbound::new(class, SessionId::NONE, &too_big)),
            Err(SealError::Oversized)
        );
    }
    assert_eq!(MessageClass::Here.bucket(), 1024);
    assert_eq!(MessageClass::Description.bucket(), 4096);
    assert_eq!(MessageClass::Candidates.bucket(), 8192);
}

#[test]
fn a_message_round_trips() {
    let mut p = Pair::confirmed();
    let s = p.baby_sends(MessageClass::Description, b"{\"sdp\":1}");
    let o = p.parent_opens(&s).unwrap();
    assert_eq!(o.message.as_slice(), b"{\"sdp\":1}");
    assert_eq!(o.class, MessageClass::Description);
    assert_eq!(o.role, Role::Baby);
    assert_eq!(o.id, s.id);
}

#[test]
fn a_wrong_key_is_a_bad_tag() {
    let mut p = Pair::confirmed();
    let s = p.baby_sends(MessageClass::Control, b"x");
    let other = derive_key(&[4; 32], Purpose::Seal).unwrap();
    assert_eq!(
        p.parent.open(&other, &mut p.rp, 9, &s.bytes),
        Err(OpenError::BadTag)
    );
}

#[test]
fn truncated_and_malformed_input_is_rejected() {
    let mut p = Pair::confirmed();
    let s = p.baby_sends(MessageClass::Control, b"x");
    for cut in [0, 1, 2, 3, 20, 27, s.bytes.len() - 1] {
        let part = Sealed {
            id: s.id,
            bytes: s.bytes.get(..cut).unwrap().to_vec(),
        };
        assert_eq!(
            p.parent_opens(&part),
            Err(OpenError::Malformed),
            "cut {cut}"
        );
    }
    let mut long = s.clone();
    long.bytes.push(0);
    assert_eq!(p.parent_opens(&long), Err(OpenError::Malformed));
    let mut v = s.clone();
    v.bytes[0] = 2;
    assert_eq!(p.parent_opens(&v), Err(OpenError::UnsupportedVersion));
    let mut c = s.clone();
    c.bytes[2] = 9;
    assert_eq!(p.parent_opens(&c), Err(OpenError::Malformed));
}

#[test]
fn a_changed_header_fails_the_tag() {
    let mut p = Pair::confirmed();
    let s = p.baby_sends(MessageClass::Control, b"x");
    let mut as_here = s.clone();
    as_here.bytes[2] = MessageClass::Here.code();
    assert_eq!(p.parent_opens(&as_here), Err(OpenError::BadTag));
    let mut as_parent = s.clone();
    as_parent.bytes[1] = 1;
    assert_eq!(p.parent_opens(&as_parent), Err(OpenError::OwnRole));
}

#[test]
fn a_reflected_envelope_is_rejected_by_role() {
    // spec: link-supervision/reflected-envelope
    let mut p = Pair::confirmed();
    let s = p.baby_sends(MessageClass::Control, b"x");
    assert_eq!(p.baby_opens(&s), Err(OpenError::OwnRole));
}

#[test]
fn a_replayed_envelope_is_rejected_and_changes_nothing() {
    let mut p = Pair::confirmed();
    let s = p.baby_sends(MessageClass::Control, b"x");
    assert!(p.parent_opens(&s).is_ok());
    assert_eq!(p.parent_opens(&s), Err(OpenError::Duplicate));
    let next = p.baby_sends(MessageClass::Control, b"y");
    assert_eq!(p.parent_opens(&next).unwrap().message.as_slice(), b"y");
}

#[test]
fn a_corrupted_copy_first_does_not_block_the_genuine_copy() {
    let mut p = Pair::confirmed();
    let genuine = p.baby_sends(MessageClass::Description, b"{\"sdp\":\"offer\"}");
    let mut corrupted = genuine.clone();
    let last = corrupted.bytes.len() - 1;
    corrupted.bytes[last] ^= 1;
    assert_eq!(p.parent_opens(&corrupted), Err(OpenError::BadTag));
    let o = p.parent_opens(&genuine).unwrap();
    assert_eq!(o.message.as_slice(), b"{\"sdp\":\"offer\"}");
    assert_eq!(p.parent_opens(&genuine), Err(OpenError::Duplicate));
}

#[test]
fn a_duplicate_through_a_second_mailbox_is_processed_once() {
    let mut p = Pair::confirmed();
    let s = p.baby_sends(MessageClass::Control, b"x");
    assert!(p.parent_opens(&s).is_ok());
    assert_eq!(p.parent_opens(&s), Err(OpenError::Duplicate));
}

#[test]
fn the_sequence_counter_runs_out_instead_of_wrapping() {
    let k = key();
    let mut r = rng(8);
    let mut s = SessionState::new(Role::Baby, SessionId::random(&mut r));
    s.next_seq = Some(u32::MAX);
    assert!(
        s.seal(
            &k,
            &mut r,
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"a")
        )
        .is_ok()
    );
    assert_eq!(
        s.seal(
            &k,
            &mut r,
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"a")
        ),
        Err(SealError::SeqExhausted)
    );
}

#[test]
fn nonces_differ_across_messages() {
    let k = key();
    let mut r = rng(9);
    let mut s = SessionState::new(Role::Baby, SessionId::random(&mut r));
    let a = s
        .seal(
            &k,
            &mut r,
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"a"),
        )
        .unwrap();
    let b = s
        .seal(
            &k,
            &mut r,
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"a"),
        )
        .unwrap();
    assert_ne!(a.id, b.id);
    assert_ne!(a.bytes, b.bytes);
}

#[test]
fn arbitrary_full_bucket_plaintext_is_refused_or_handled_without_panic() {
    let mut p = Pair::confirmed();
    // A plaintext whose length field is larger than the bucket allows.
    let mut plain = vec![0u8; BUCKET_1K];
    plain[32..36].copy_from_slice(&0u32.to_be_bytes());
    plain[36..38].copy_from_slice(&u16::MAX.to_be_bytes());
    let s = seal_raw_plaintext(
        &p.k,
        &RawPlaintext {
            role: Role::Baby,
            class: MessageClass::Control,
            plaintext: &plain,
            nonce: [5; NONCE_LEN],
        },
    )
    .unwrap();
    assert_eq!(p.parent_opens(&s), Err(OpenError::Malformed));
    assert_eq!(
        seal_raw_plaintext(
            &p.k,
            &RawPlaintext {
                role: Role::Baby,
                class: MessageClass::Control,
                plaintext: &plain[1..],
                nonce: [6; NONCE_LEN],
            }
        ),
        Err(SealError::Oversized)
    );
}

proptest! {
    #[test]
    fn any_message_round_trips(msg in proptest::collection::vec(any::<u8>(), 0..=1024 - PLAINTEXT_HEAD_LEN - PLAINTEXT_TAIL_LEN)) {
        let mut p = Pair::confirmed();
        let s = p.baby_sends(MessageClass::Control, &msg);
        let o = p.parent_opens(&s).unwrap();
        prop_assert_eq!(o.message.as_slice(), msg.as_slice());
    }

    #[test]
    fn no_envelope_is_ever_opened_twice(msgs in proptest::collection::vec(any::<u8>(), 1..8)) {
        let mut p = Pair::confirmed();
        let sent: Vec<_> = msgs.iter().map(|m| p.baby_sends(MessageClass::Control, &[*m])).collect();
        for s in &sent {
            prop_assert!(p.parent_opens(s).is_ok());
        }
        for s in &sent {
            prop_assert_eq!(p.parent_opens(s).err(), Some(OpenError::Duplicate));
        }
    }

    #[test]
    fn a_reflected_envelope_is_never_accepted(msg in proptest::collection::vec(any::<u8>(), 0..100)) {
        let mut p = Pair::confirmed();
        let s = p.baby_sends(MessageClass::Control, &msg);
        prop_assert_eq!(p.baby_opens(&s).err(), Some(OpenError::OwnRole));
    }

    #[test]
    fn any_bit_flip_is_rejected(idx in 0usize..(1024 + 3 + NONCE_LEN + TAG_LEN), bit in 0u8..8) {
        let mut p = Pair::confirmed();
        let s = p.baby_sends(MessageClass::Control, b"payload");
        let mut tampered = s.clone();
        tampered.bytes[idx] ^= 1 << bit;
        prop_assert!(p.parent_opens(&tampered).is_err());
        prop_assert!(p.parent_opens(&s).is_ok());
    }

    #[test]
    fn arbitrary_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let mut p = Pair::confirmed();
        let s = Sealed { id: [0; NONCE_LEN], bytes };
        let _ = p.parent_opens(&s);
    }

    #[test]
    fn arbitrary_authenticated_plaintext_never_panics_and_never_promotes_without_a_challenge(
        plain in proptest::collection::vec(any::<u8>(), BUCKET_1K),
        class_ix in 0usize..2,
    ) {
        let mut p = Pair::confirmed();
        let before = p.parent.peer_session();
        let class = [MessageClass::Here, MessageClass::Control][class_ix];
        let raw = RawPlaintext {
            role: Role::Baby,
            class,
            plaintext: &plain,
            nonce: [3; NONCE_LEN],
        };
        let s = seal_raw_plaintext(&p.k, &raw).unwrap();
        if let Ok(o) = p.parent_opens(&s) {
            prop_assert!(!o.confirmed);
        }
        prop_assert_eq!(p.parent.peer_session(), before);
    }
}

#[test]
fn every_open_error_is_named_after_its_variant() {
    // `BadTag` is "bad_tag": the stable name is the variant name in snake case.
    for (error, name) in OpenError::NAMES {
        let snake = format!("{error:?}")
            .chars()
            .fold(String::new(), |mut acc, c| {
                if c.is_uppercase() && !acc.is_empty() {
                    acc.push('_');
                }
                acc.extend(c.to_lowercase());
                acc
            });
        assert_eq!(snake, name);
        assert_eq!(error.as_str(), name);
    }
}
