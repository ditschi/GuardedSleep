//! The DTLS fingerprint binding of an attempt.

use crate::common::*;
use crate::support::parent_with_an_unverified_attempt;
use guardedsleep_core::link::{Link, LinkAction, LinkEvent, LinkInput, LinkState};
use guardedsleep_core::protocol::Role;
use serde_json::json;

fn connected_within(w: &mut World, ms: u64) -> bool {
    w.start(BABY, 1);
    w.start(PARENT, 2);
    w.advance(ms);
    w.state(BABY) == LinkState::Connected && w.state(PARENT) == LinkState::Connected
}

#[test]
fn a_dtls_fingerprint_mismatch_never_verifies_even_with_a_valid_proof() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.set_dtls(PARENT, Dtls::Mismatch);
    assert!(!connected_within(&mut w, 3_000));
    assert_ne!(w.state(PARENT), LinkState::Connected);
    assert!(w.count_events(PARENT, 0, failed("dtls_fingerprint_mismatch")) >= 1);
    // Two in a row at first pairing are terminal, like a wrong key.
    w.advance(10_000);
    assert_eq!(w.state(PARENT), LinkState::FailedNeedsUser);
    assert_eq!(
        w.status(PARENT).key.as_deref(),
        Some("pairing_key_mismatch")
    );
}

#[test]
fn a_dtls_fingerprint_mismatch_after_pairing_is_a_security_warning_and_not_terminal() {
    let mut w = World::empty();
    let mut baby = cfg(Role::Baby, &PSK_A);
    baby.paired_before = true;
    let mut parent = cfg(Role::Parent, &PSK_A);
    parent.paired_before = true;
    w.add_node(baby);
    w.add_node(parent);
    w.set_dtls(PARENT, Dtls::Mismatch);
    assert!(!connected_within(&mut w, 30_000));
    assert_ne!(w.state(PARENT), LinkState::FailedNeedsUser);
    assert!(w.count_events(PARENT, 0, security_warning("wrong_key_attempt")) >= 1);
}

#[test]
fn a_missing_dtls_report_ends_the_attempt() {
    // The attempt timeout itself is covered in `attempt/tests/dtls.rs`. In a first pairing the
    // baby now waits for the parent's pin before it trusts the attempt, so it gives up on a
    // parent that never verifies (10 s) before the 25 s attempt timeout; the parent sees the
    // channel close.
    let mut w = World::pair(&PSK_A, &PSK_A);
    // Only the parent is silent: the baby waits for the parent's pin (option B) and never
    // verifies alone, so liveness (15 s) cannot replace the attempt before the parent's timeout.
    w.set_dtls(PARENT, Dtls::Silent);
    assert!(!connected_within(&mut w, 5_000));
    assert_ne!(w.state(PARENT), LinkState::Connected);
    w.advance(20_000);
    assert!(w.count_events(PARENT, 0, failed("data_channel_closed")) >= 1);
}

#[test]
fn the_dtls_requirement_can_be_switched_off_for_platforms_without_stats() {
    let mut w = World::empty();
    for role in [Role::Baby, Role::Parent] {
        let mut c = cfg(role, &PSK_A);
        c.require_dtls_fingerprint = false;
        w.add_node(c);
        w.set_dtls(w.nodes.len() - 1, Dtls::Silent);
    }
    assert!(connected_within(&mut w, 5_000));
}

/// Hand-driven parent that receives `offer_sdp` from the baby and answers; returns the actions of
/// the DataChannel open.
fn parent_with_offer(offer_sdp: &str, answer_sdp: &str) -> (Link, Vec<LinkAction>) {
    // The baby confirms its session first, as a real one would; then it offers.
    let offer = json!({"type":"sdp","aid":"1f2e3d4c5b6a79880918273645546372",
        "sdp":{"type":"offer","sdp":offer_sdp}});
    let (mut link, _, attempt) = parent_with_an_unverified_attempt(&offer);
    link.handle(
        5,
        LinkInput::AttemptLocalDescription {
            attempt,
            sdp_type: "answer".into(),
            sdp: answer_sdp.into(),
        },
    );
    let acts = link.handle(6, LinkInput::AttemptDataOpen { attempt });
    (link, acts)
}

fn sdp_with_lines(lines: &[String]) -> String {
    format!(
        "v=0\r\n{}\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=sendonly\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=recvonly\r\n",
        lines.join("\r\n")
    )
}

fn fp_line(seed: u8) -> String {
    let fp: String = (0..32u8)
        .map(|i| format!("{:02x}", seed.wrapping_add(i)))
        .collect();
    format!("a=fingerprint:sha-256 {}", colon_fingerprint(&fp))
}

fn failed_reason(acts: &[LinkAction]) -> Option<String> {
    acts.iter().find_map(|a| match a {
        LinkAction::Emit {
            event: LinkEvent::Failed { reason },
        } => Some(reason.clone()),
        _ => None,
    })
}

// spec: pairing/only-a-hidden-fingerprint
#[test]
fn an_offer_whose_only_fingerprint_is_hidden_in_another_line_fails_as_fingerprint_invalid() {
    let answer = format!(
        "v=0\r\nm=audio 9 X 1\r\na=recvonly\r\nm=audio 9 X 1\r\na=sendonly\r\n{}\r\n",
        fp_line(0x40)
    );
    let hidden_only = format!(
        "v=0\r\ns={}\r\nm=audio 9 X 1\r\na=sendonly\r\nm=audio 9 X 1\r\na=recvonly\r\n",
        fp_line(0x10)
    );
    let (_, acts) = parent_with_offer(&hidden_only, &answer);
    assert_eq!(failed_reason(&acts).as_deref(), Some("fingerprint_invalid"));
}

#[test]
fn ambiguous_or_hidden_sdp_fingerprints_fail_the_attempt_as_fingerprint_invalid() {
    let good_answer = format!(
        "v=0\r\nm=audio 9 X 1\r\na=recvonly\r\nm=audio 9 X 1\r\na=sendonly\r\n{}\r\n",
        fp_line(0x40)
    );
    let hidden = format!(
        "v=0\r\ns={}\r\nm=audio 9 X 1\r\na=sendonly\r\nm=audio 9 X 1\r\na=recvonly\r\n{}\r\n",
        fp_line(0x10),
        fp_line(0x20)
    );
    let hidden_only = format!(
        "v=0\r\ns={}\r\nm=audio 9 X 1\r\na=sendonly\r\nm=audio 9 X 1\r\na=recvonly\r\n",
        fp_line(0x10)
    );
    let two = sdp_with_lines(&[fp_line(0x10), fp_line(0x20)]);
    let sha1_only = sdp_with_lines(&["a=fingerprint:sha-1 AA:BB:CC:DD".to_owned()]);
    for (name, offer) in [
        ("hidden in s=", hidden_only),
        ("two values", two),
        ("sha-1", sha1_only),
    ] {
        let (_, acts) = parent_with_offer(&offer, &good_answer);
        assert_eq!(
            failed_reason(&acts).as_deref(),
            Some("fingerprint_invalid"),
            "{name}"
        );
    }
    // A fingerprint hidden in s= next to the real line is not a failure by itself: the real line
    // is the one that counts (and it is what libwebrtc authenticates).
    let (_, acts) = parent_with_offer(&hidden, &good_answer);
    assert_eq!(failed_reason(&acts), None);
    // A bad local SDP is held to the same rule.
    let (_, acts) = parent_with_offer(
        &sdp_with_lines(&[fp_line(0x10)]),
        "v=0\r\nm=audio 9 X 1\r\na=recvonly\r\nm=audio 9 X 1\r\na=sendonly\r\n",
    );
    assert_eq!(failed_reason(&acts).as_deref(), Some("fingerprint_invalid"));
}

// spec: pairing/dtls-runs-against-another-certificate
#[test]
fn a_matching_proof_with_a_dtls_fingerprint_that_differs_from_the_sdp_does_not_verify() {
    // The parent sees a valid-looking offer; the platform reports another certificate.
    let offer = sdp_with_lines(&[fp_line(0x10)]);
    let answer = format!(
        "v=0\r\nm=audio 9 X 1\r\na=recvonly\r\nm=audio 9 X 1\r\na=sendonly\r\n{}\r\n",
        fp_line(0x40)
    );
    let (mut link, _) = parent_with_offer(&offer, &answer);
    let attempt = link.live_attempt().unwrap();
    let acts = link.handle(
        7,
        LinkInput::AttemptDtlsFingerprint {
            attempt,
            fingerprint: colon_fingerprint(&"cd".repeat(32)),
        },
    );
    assert_eq!(
        failed_reason(&acts).as_deref(),
        Some("dtls_fingerprint_mismatch")
    );
    assert!(
        acts.iter()
            .any(|a| matches!(a, LinkAction::CloseAttempt { .. }))
    );
    assert_ne!(link.status().unwrap().state, LinkState::Connected);
}
