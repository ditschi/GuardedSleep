//! The pairing proof: who verifies, who mismatches and what is buffered.

use super::common::*;
use crate::attempt::{Attempt, AttemptEvent};
use crate::pairing::pair_proof_mac_v3;
use crate::protocol::Role;

#[test]
fn matching_psk_verifies_both_sides_and_both_send_heartbeats() {
    let OpenPair {
        mut baby,
        mut parent,
        baby_proof,
        parent_proof,
    } = open_pair(&PSK, &PSK);
    let pe = parent.on_data_message(at(6), &baby_proof);
    let be = baby.on_data_message(at(6), &parent_proof);
    assert!(pe.contains(&AttemptEvent::Verified) && be.contains(&AttemptEvent::Verified));
    assert!(sends_heartbeat(&pe));
    assert!(sends_heartbeat(&be));
    assert!(baby.is_verified() && parent.is_verified());
}

#[test]
fn wrong_psk_is_a_mismatch_and_finishes_the_attempt() {
    let OpenPair {
        mut baby,
        mut parent,
        baby_proof,
        parent_proof,
    } = open_pair(&[1u8; 32], &[2u8; 32]);
    assert_eq!(
        parent.on_data_message(at(6), &baby_proof),
        vec![AttemptEvent::Mismatch]
    );
    assert_eq!(
        baby.on_data_message(at(6), &parent_proof),
        vec![AttemptEvent::Mismatch]
    );
    assert!(!baby.is_verified() && baby.is_finished());
    assert!(baby.tick(at(100_000)).is_empty());
}

#[test]
fn a_reflected_proof_never_verifies_the_baby() {
    let OpenPair {
        mut baby,
        baby_proof,
        ..
    } = open_pair(&PSK, &PSK);
    // An attacker that only knows the room reflects the baby's own proof back to it.
    assert_eq!(
        baby.on_data_message(at(6), &baby_proof),
        vec![AttemptEvent::Mismatch]
    );
    assert!(!baby.is_verified());
}

#[test]
fn a_reflected_proof_never_verifies_the_parent() {
    let OpenPair {
        mut parent,
        parent_proof,
        ..
    } = open_pair(&PSK, &PSK);
    assert_eq!(
        parent.on_data_message(at(6), &parent_proof),
        vec![AttemptEvent::Mismatch]
    );
}

#[test]
fn proof_is_bound_to_this_attempts_fingerprints() {
    let OpenPair { mut parent, .. } = open_pair(&PSK, &PSK);
    let replay = pair_proof_mac_v3(&PSK, Role::Baby, "room", "ffff", "eeee").unwrap();
    assert_eq!(
        parent.on_data_message(at(6), &proof_text(&replay)),
        vec![AttemptEvent::Mismatch]
    );
}

#[test]
fn early_peer_proof_is_buffered_until_own_proof_can_be_computed() {
    let (mut baby, mut parent) = offered_pair(cfg(Role::Baby, &PSK), cfg(Role::Parent, &PSK));
    let pp = texts(&parent.on_data_open(at(2))).pop().unwrap();
    // The parent's proof arrives at the baby before the baby has the answer SDP.
    assert!(baby.on_data_message(at(3), &pp).is_empty());
    baby.on_data_open(at(3));
    let ev = baby
        .on_remote_description(at(4), peer(PARENT_AID, "answer", &answer_sdp(&fpc(0xcc))))
        .unwrap();
    assert!(ev.contains(&AttemptEvent::Verified));
}

#[test]
fn only_the_first_early_proof_is_kept() {
    let mut baby = Attempt::new(cfg(Role::Baby, &PSK), at(0));
    let (bs, ps) = (offer_sdp(&fpc(0xaa)), answer_sdp(&fpc(0xcc)));
    baby.on_local_description(at(1), desc("offer", &bs));
    baby.on_data_open(at(1));
    let good = pair_proof_mac_v3(&PSK, Role::Parent, "room", &fph(0xcc), &fph(0xaa)).unwrap();
    baby.on_data_message(at(2), &proof_text(&"0".repeat(64)));
    baby.on_data_message(at(2), &proof_text(&good));
    let ev = baby
        .on_remote_description(at(3), peer(PARENT_AID, "answer", &ps))
        .unwrap();
    assert!(ev.contains(&AttemptEvent::Mismatch));
}

#[test]
fn app_messages_before_verification_are_dropped_and_do_not_count_as_alive() {
    let mut parent = Attempt::new(cfg(Role::Parent, &PSK), at(0));
    let ev = parent.on_data_message(at(1), r#"{"type":"noise_alert","v":3,"rms":0.9,"t":1}"#);
    assert!(ev.is_empty());
}

#[test]
fn dev_bypass_verifies_on_data_channel_open() {
    let mut c = cfg(Role::Parent, &PSK);
    c.psk = None;
    let mut a = Attempt::new(c, at(0));
    assert!(a.on_data_open(at(1)).contains(&AttemptEvent::Verified));
}

#[test]
fn missing_or_ambiguous_fingerprints_fail_the_attempt() {
    let two = format!(
        "{}a=fingerprint:sha-256 {}\r\n",
        offer_sdp(&fpc(0xaa)),
        fpc(0xbb)
    );
    let hidden = format!(
        "v=0\r\ns=a=fingerprint:sha-256 {}\r\nm=audio 9 X 1\r\na=sendonly\r\n",
        fpc(0xaa)
    );
    for remote in ["v=0\r\n".to_owned(), two, hidden] {
        let mut parent = Attempt::new(cfg(Role::Parent, &PSK), at(0));
        parent
            .on_remote_description(at(0), peer(BABY_AID, "offer", &remote))
            .unwrap();
        parent.on_local_description(at(0), desc("answer", &answer_sdp(&fpc(0xcc))));
        let ev = parent.on_data_open(at(1));
        assert_eq!(ev, vec![AttemptEvent::Failed("fingerprint_invalid".into())]);
    }
}

#[test]
fn the_local_sdp_is_held_to_the_same_fingerprint_rule() {
    let mut parent = Attempt::new(cfg(Role::Parent, &PSK), at(0));
    parent
        .on_remote_description(at(0), peer(BABY_AID, "offer", &offer_sdp(&fpc(0xaa))))
        .unwrap();
    parent.on_local_description(
        at(0),
        desc(
            "answer",
            &format!("v=0\r\n{M}a=recvonly\r\n{M}a=sendonly\r\n"),
        ),
    );
    assert_eq!(
        parent.on_data_open(at(1)),
        vec![AttemptEvent::Failed("fingerprint_invalid".into())]
    );
}
