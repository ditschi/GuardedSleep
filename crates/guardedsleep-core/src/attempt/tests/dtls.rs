//! The DTLS fingerprint report: the second half of verification when it is required.

use super::common::*;
use crate::attempt::audio_scan::Dir;
use crate::attempt::{Attempt, AttemptEvent};
use crate::pairing::pair_proof_mac_v3;
use crate::protocol::Role;

#[test]
fn proof_alone_does_not_verify_when_a_dtls_fingerprint_is_required() {
    let OpenPair {
        mut baby,
        mut parent,
        baby_proof,
        parent_proof,
    } = open_dtls_pair();
    assert!(parent.on_data_message(at(6), &baby_proof).is_empty());
    assert!(baby.on_data_message(at(6), &parent_proof).is_empty());
    assert!(!parent.is_verified() && !baby.is_verified());
    // Without the report the attempt times out like any unverified one.
    assert_eq!(
        parent.tick(at(20_000)),
        vec![AttemptEvent::Failed("attempt_timeout".into())]
    );
}

#[test]
fn a_matching_report_after_the_proof_completes_verification() {
    let OpenPair {
        mut baby,
        mut parent,
        baby_proof,
        parent_proof,
    } = open_dtls_pair();
    parent.on_data_message(at(6), &baby_proof);
    baby.on_data_message(at(6), &parent_proof);
    // The colon form as WebRTC stats deliver it, and the normalized one.
    let ev = parent.on_dtls_fingerprint(at(7), &fpc(0xaa));
    assert!(ev.contains(&AttemptEvent::Verified));
    assert!(sends_heartbeat(&ev));
    let ev = baby.on_dtls_fingerprint(at(7), &fph(0xcc));
    assert!(ev.contains(&AttemptEvent::Verified));
    assert!(parent.is_verified() && baby.is_verified());
}

#[test]
fn a_matching_report_before_the_proof_completes_verification() {
    let OpenPair {
        mut baby,
        mut parent,
        baby_proof,
        parent_proof,
    } = open_dtls_pair();
    assert!(parent.on_dtls_fingerprint(at(6), &fpc(0xaa)).is_empty());
    assert!(baby.on_dtls_fingerprint(at(6), &fpc(0xcc)).is_empty());
    let parent_ev = parent.on_data_message(at(7), &baby_proof);
    let baby_ev = baby.on_data_message(at(7), &parent_proof);
    assert!(parent_ev.contains(&AttemptEvent::Verified));
    assert!(baby_ev.contains(&AttemptEvent::Verified));
}

/// A baby with a DTLS report already in and its own offer made, before the answer.
fn baby_with_early_report(report: &str) -> Attempt {
    let mut baby = Attempt::new(dtls_cfg(Role::Baby), at(0));
    baby.on_local_description(at(1), desc(SdpType::Offer, &offer_sdp(&fpc(0xaa))));
    assert!(baby.on_dtls_fingerprint(at(2), report).is_empty());
    baby.on_data_open(at(3));
    baby
}

#[test]
fn a_report_before_the_sdps_are_complete_is_kept() {
    let ps = answer_sdp(&fpc(0xcc));
    let mut baby = baby_with_early_report(&fpc(0xcc));
    baby.on_remote_description(at(4), peer(PARENT_AID, SdpType::Answer, &ps))
        .unwrap();
    let good = pair_proof_mac_v3(&PSK, Role::Parent, "room", &fph(0xcc), &fph(0xaa)).unwrap();
    assert!(
        baby.on_data_message(at(5), &proof_text(&good))
            .contains(&AttemptEvent::Verified)
    );
}

#[test]
fn a_kept_report_that_is_wrong_fails_the_attempt_as_soon_as_the_remote_sdp_is_known() {
    let mut baby = baby_with_early_report(&fpc(0x11));
    let ev = takes_standard_answer(&mut baby, at(4)).unwrap();
    assert!(ev.contains(&AttemptEvent::DtlsMismatch));
    assert!(!ev.contains(&AttemptEvent::Verified));
    assert!(baby.is_finished());
}

#[test]
fn dtls_fingerprint_mismatch_never_verifies_even_with_a_matching_proof() {
    for report in [
        fpc(0x11).to_string(),
        "AA:BB".to_owned(),
        String::new(),
        "zz".repeat(32),
    ] {
        let OpenPair {
            mut baby,
            mut parent,
            baby_proof,
            parent_proof,
        } = open_dtls_pair();
        parent.on_data_message(at(6), &baby_proof);
        baby.on_data_message(at(6), &parent_proof);
        assert_eq!(
            parent.on_dtls_fingerprint(at(7), &report),
            vec![AttemptEvent::DtlsMismatch]
        );
        assert!(parent.is_finished() && !parent.is_verified());
        // Nothing revives it, not even the right fingerprint afterwards.
        assert!(parent.on_dtls_fingerprint(at(8), &fpc(0xaa)).is_empty());
        assert!(parent.on_data_message(at(9), &baby_proof).is_empty());
        assert!(!parent.is_verified());
    }
}

#[test]
fn only_the_first_dtls_report_counts() {
    let OpenPair {
        mut parent,
        baby_proof,
        ..
    } = open_dtls_pair();
    assert!(parent.on_dtls_fingerprint(at(5), &fpc(0xaa)).is_empty());
    assert!(parent.on_dtls_fingerprint(at(5), &fpc(0x11)).is_empty());
    parent.on_data_message(at(6), &baby_proof);
    assert!(parent.is_verified());
}

#[test]
fn a_report_is_optional_when_not_required() {
    let (_baby, parent) = verified_pair();
    assert!(parent.is_verified());
}

#[test]
fn a_report_that_is_not_required_is_still_checked() {
    let OpenPair {
        mut parent,
        baby_proof,
        ..
    } = open_pair();
    assert_eq!(
        parent.on_dtls_fingerprint(at(5), &fpc(0x11)),
        vec![AttemptEvent::DtlsMismatch]
    );
    assert!(parent.on_data_message(at(6), &baby_proof).is_empty());
    assert!(!parent.is_verified());
}

/// An SDP whose real fingerprint is hidden in `s=` while the relay's own sits on the real line.
fn hidden_fingerprint_sdp(real: &SdpFingerprint, monitor: Dir, talk: Dir) -> Sdp {
    let mitm = fpc(0x77);
    let (monitor, talk) = (attribute(monitor), attribute(talk));
    Sdp(format!(
        "v=0\r\ns=a=fingerprint:sha-256 {real}\r\nm=audio 9 X 1\r\na={monitor}\r\nm=audio 9 X 1\r\na={talk}\r\na=fingerprint:sha-256 {mitm}\r\n"
    ))
}

#[test]
fn fingerprint_confusion_in_the_sdp_never_verifies() {
    // The relay hides the other side's real fingerprint in `s=` and presents its own on the
    // real line; both ends relay the proofs through it. Proofs bind the real lines, so they
    // cannot match, and the DTLS certificate is the relay's.
    let mut baby = Attempt::new(dtls_cfg(Role::Baby), at(0));
    let mut parent = Attempt::new(dtls_cfg(Role::Parent), at(0));
    let ps = answer_sdp(&fpc(0xcc));
    baby.on_local_description(at(1), desc(SdpType::Offer, &offer_sdp(&fpc(0xaa))));
    let offer = hidden_fingerprint_sdp(&fpc(0xaa), Dir::SendOnly, Dir::RecvOnly);
    parent
        .on_remote_description(at(2), peer(BABY_AID, SdpType::Offer, &offer))
        .unwrap();
    parent.on_local_description(at(3), desc(SdpType::Answer, &ps));
    let answer = hidden_fingerprint_sdp(&fpc(0xcc), Dir::RecvOnly, Dir::SendOnly);
    baby.on_remote_description(at(4), peer(PARENT_AID, SdpType::Answer, &answer))
        .unwrap();
    let bp = texts(&baby.on_data_open(at(5))).pop().unwrap();
    let pp = texts(&parent.on_data_open(at(5))).pop().unwrap();
    assert_eq!(
        parent.on_data_message(at(6), &bp),
        vec![AttemptEvent::Mismatch]
    );
    assert_eq!(
        baby.on_data_message(at(6), &pp),
        vec![AttemptEvent::Mismatch]
    );
    assert!(!parent.is_verified() && !baby.is_verified());
}
