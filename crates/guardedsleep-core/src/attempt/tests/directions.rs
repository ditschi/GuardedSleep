//! The audio-direction rule: local descriptions, the baby's reading of the answer and the SDP
//! scanner underneath.

use super::common::*;
use crate::attempt::audio_scan::{AudioLine, Dir, audio_lines};
use crate::attempt::{Attempt, AttemptEvent};
use crate::protocol::Role;

fn local_fails(role: Role, kind: SdpType, body: &Sdp, key: &str) {
    let mut a = Attempt::new(cfg(role), at(0));
    let ev = a.on_local_description(at(0), desc(kind, body));
    assert_eq!(ev, vec![AttemptEvent::Failed(key.into())], "{body}");
    assert!(a.is_finished());
}

/// Local descriptions with two lines of the given directions are refused.
fn refuses_lines(role: Role, kind: SdpType, fp: &SdpFingerprint, directions: &[(Dir, Dir)]) {
    let key = match role {
        Role::Baby => "baby_sdp_bad_direction",
        Role::Parent => "parent_sdp_bad_direction",
    };
    for &(monitor, talk) in directions {
        local_fails(role, kind, &two_lines(monitor, talk, fp), key);
    }
}

#[test]
fn baby_refuses_an_offer_whose_lines_have_the_wrong_directions() {
    refuses_lines(
        Role::Baby,
        SdpType::Offer,
        &fpc(0xaa),
        &[
            // first line not sendonly
            (Dir::SendRecv, Dir::RecvOnly),
            (Dir::RecvOnly, Dir::RecvOnly),
            (Dir::Inactive, Dir::RecvOnly),
            // talk line not recvonly (the baby would send on it)
            (Dir::SendOnly, Dir::SendOnly),
            (Dir::SendOnly, Dir::SendRecv),
            (Dir::SendOnly, Dir::Inactive),
        ],
    );
    // a rejected talk line
    local_fails(
        Role::Baby,
        SdpType::Offer,
        &Sdp(format!(
            "v=0\r\n{M}a=sendonly\r\nm=audio 0 X 1\r\na=recvonly\r\n"
        )),
        "baby_sdp_bad_direction",
    );
}

#[test]
fn baby_refuses_an_offer_with_the_wrong_number_of_lines() {
    let fp = fpc(0xaa);
    for body in [
        Sdp(format!(
            "v=0\r\n{M}a=sendonly\r\na=fingerprint:sha-256 {fp}\r\n"
        )),
        Sdp(format!("v=0\r\n{M}{M}a=fingerprint:sha-256 {fp}\r\n")),
        Sdp(format!("v=0\r\na=fingerprint:sha-256 {fp}\r\n")),
        Sdp(format!(
            "v=0\r\n{M}a=sendonly\r\n{M}a=recvonly\r\n{M}a=recvonly\r\n"
        )),
    ] {
        local_fails(Role::Baby, SdpType::Offer, &body, "baby_sdp_bad_direction");
    }
}

#[test]
fn parent_refuses_an_answer_that_breaks_the_direction_rule() {
    let fp = fpc(0xcc);
    refuses_lines(
        Role::Parent,
        SdpType::Answer,
        &fp,
        &[
            // would send on the monitoring line
            (Dir::SendOnly, Dir::SendOnly),
            (Dir::SendRecv, Dir::SendOnly),
            (Dir::Inactive, Dir::SendOnly),
            // talk line that would receive
            (Dir::RecvOnly, Dir::RecvOnly),
            (Dir::RecvOnly, Dir::SendRecv),
        ],
    );
    // one line, none
    for body in [
        Sdp(format!(
            "v=0\r\n{M}a=recvonly\r\na=fingerprint:sha-256 {fp}\r\n"
        )),
        Sdp(format!("v=0\r\na=fingerprint:sha-256 {fp}\r\n")),
    ] {
        local_fails(
            Role::Parent,
            SdpType::Answer,
            &body,
            "parent_sdp_bad_direction",
        );
    }
}

fn accepts_local(role: Role, kind: SdpType, body: &Sdp) {
    let mut a = Attempt::new(cfg(role), at(0));
    let ev = a.on_local_description(at(0), desc(kind, body));
    assert!(matches!(ev.as_slice(), [AttemptEvent::Signal(_)]), "{body}");
}

#[test]
fn both_roles_accept_the_documented_directions() {
    let fp = fpc(0xaa);
    accepts_local(
        Role::Baby,
        SdpType::Offer,
        &two_lines(Dir::SendOnly, Dir::RecvOnly, &fp),
    );
    accepts_local(
        Role::Parent,
        SdpType::Answer,
        &two_lines(Dir::RecvOnly, Dir::SendOnly, &fp),
    );
}

#[test]
fn a_parent_may_answer_with_an_inactive_or_rejected_talk_line() {
    let fp = fpc(0xaa);
    // an `inactive` talk line: this parent cannot talk
    accepts_local(
        Role::Parent,
        SdpType::Answer,
        &two_lines(Dir::RecvOnly, Dir::Inactive, &fp),
    );
    // port 0 counts as inactive, whatever the attribute says
    accepts_local(
        Role::Parent,
        SdpType::Answer,
        &Sdp(format!(
            "v=0\r\n{M}a=recvonly\r\nm=audio 0 X 1\r\na=sendonly\r\n"
        )),
    );
}

#[test]
fn the_direction_check_can_be_disabled_for_the_legacy_session() {
    for (role, kind) in [
        (Role::Baby, SdpType::Offer),
        (Role::Parent, SdpType::Answer),
    ] {
        let mut c = cfg(role);
        c.check_audio_directions = false;
        let mut a = Attempt::new(c, at(0));
        let ev = a.on_local_description(at(0), desc(kind, &Sdp("v=0\r\n".into())));
        assert!(matches!(ev.as_slice(), [AttemptEvent::Signal(_)]));
        // and the remote answer is not read either
        assert_eq!(a.talk_line_accepted(), None);
    }
}

fn line(dir: Option<Dir>, rejected: bool) -> AudioLine {
    AudioLine { dir, rejected }
}

#[test]
fn a_section_takes_its_own_direction_before_the_session_one() {
    assert_eq!(
        audio_lines(&Sdp(format!("v=0\r\na=sendonly\r\n{M}"))),
        vec![line(Some(Dir::SendOnly), false)]
    );
    assert_eq!(
        audio_lines(&Sdp(format!("v=0\r\na=sendonly\r\n{M}a=recvonly\r\n"))),
        vec![line(Some(Dir::RecvOnly), false)]
    );
}

#[test]
fn an_ambiguous_or_missing_direction_is_no_direction() {
    // Contradicting attributes in one section.
    assert_eq!(
        audio_lines(&Sdp(format!("v=0\r\n{M}a=sendonly\r\na=recvonly\r\n"))),
        vec![line(None, false)]
    );
    // No attribute at all (the default `sendrecv` is never assumed).
    assert_eq!(
        audio_lines(&Sdp(format!("v=0\r\n{M}"))),
        vec![line(None, false)]
    );
    assert_eq!(audio_lines("v=0\r\n"), vec![]);
}

#[test]
fn other_media_are_skipped_and_do_not_leak_their_direction() {
    assert_eq!(
        audio_lines(&format!(
            "v=0\r\n{M}a=sendonly\r\nm=video 9 X 96\r\na=sendrecv\r\nm=application 9 X webrtc-datachannel\r\n"
        )),
        vec![line(Some(Dir::SendOnly), false)]
    );
}

#[test]
fn port_zero_is_rejected_and_lf_line_endings_are_accepted() {
    assert_eq!(
        audio_lines("v=0\r\nm=audio 0 X 1\r\na=sendonly\r\n"),
        vec![line(Some(Dir::SendOnly), true)]
    );
    assert_eq!(
        audio_lines("v=0\nm=audio 9 X 1\na=sendonly\nm=audio 9 X 1\na=recvonly\n"),
        vec![
            line(Some(Dir::SendOnly), false),
            line(Some(Dir::RecvOnly), false)
        ]
    );
}

/// A baby that has made its offer and takes `answer` as the parent's reply.
fn baby_takes_answer(answer: &Sdp) -> (Attempt, Option<Vec<AttemptEvent>>) {
    let mut baby = Attempt::new(cfg(Role::Baby), at(0));
    baby.on_local_description(at(0), desc(SdpType::Offer, &offer_sdp(&fpc(0xaa))));
    let ev = baby.on_remote_description(at(1), peer(PARENT_AID, SdpType::Answer, answer));
    (baby, ev)
}

#[test]
fn baby_reads_a_sendonly_talk_line_as_a_parent_that_can_talk() {
    let (baby, ev) = baby_takes_answer(&two_lines(Dir::RecvOnly, Dir::SendOnly, &fpc(0xcc)));
    assert!(ev.is_some());
    assert_eq!(baby.talk_line_accepted(), Some(true));
}

#[test]
fn baby_reads_any_other_talk_line_as_no_talk() {
    let fp = fpc(0xcc);
    for talk in [Dir::Inactive, Dir::RecvOnly, Dir::SendRecv] {
        let (baby, ev) = baby_takes_answer(&two_lines(Dir::RecvOnly, talk, &fp));
        assert!(ev.is_some_and(|e| e.is_empty()), "{talk:?}");
        assert_eq!(baby.talk_line_accepted(), Some(false), "{talk:?}");
    }
    // A rejected talk line and a missing one both mean no talk.
    let rejected = Sdp(format!(
        "v=0\r\n{M}a=recvonly\r\nm=audio 0 X 1\r\na=sendonly\r\n"
    ));
    assert_eq!(
        baby_takes_answer(&rejected).0.talk_line_accepted(),
        Some(false)
    );
    let missing = Sdp(format!(
        "v=0\r\n{M}a=recvonly\r\na=fingerprint:sha-256 {fp}\r\n"
    ));
    assert_eq!(
        baby_takes_answer(&missing).0.talk_line_accepted(),
        Some(false)
    );
}

#[test]
fn before_an_answer_there_is_nothing_to_know_about_the_talk_line() {
    let baby = Attempt::new(cfg(Role::Baby), at(0));
    assert_eq!(baby.talk_line_accepted(), None);
}

#[test]
fn baby_fails_the_attempt_on_an_answer_that_sends_on_the_monitoring_line() {
    let fp = fpc(0xcc);
    for answer in [
        two_lines(Dir::SendRecv, Dir::SendOnly, &fp),
        two_lines(Dir::SendOnly, Dir::SendOnly, &fp),
        two_lines(Dir::Inactive, Dir::SendOnly, &fp),
        // monitoring line rejected, no audio at all, a third line
        Sdp(format!(
            "v=0\r\nm=audio 0 X 1\r\na=recvonly\r\n{M}a=sendonly\r\n"
        )),
        Sdp(format!("v=0\r\na=fingerprint:sha-256 {fp}\r\n")),
        Sdp(format!(
            "v=0\r\n{M}a=recvonly\r\n{M}a=sendonly\r\n{M}a=sendonly\r\n"
        )),
    ] {
        let (baby, ev) = baby_takes_answer(&answer);
        assert_eq!(
            ev,
            Some(vec![AttemptEvent::Failed(
                "parent_sdp_bad_direction".into()
            )]),
            "{answer}"
        );
        assert!(baby.is_finished());
        assert!(!baby.sdp_exchanged());
    }
}
