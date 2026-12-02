//! Forged, reflected and mismatching proofs, keys and certificates.

use crate::common::*;
use crate::handshake::{
    answer, applies_a_description, baby_waiting_for_an_answer, creates_attempt, offer,
};
use crate::support::joined_link;
use guardedsleep_core::envelope::MessageClass;
use guardedsleep_core::link::{Link, LinkAction, LinkEvent, LinkInput, LinkState};
use guardedsleep_core::protocol::Role;
use serde_json::Value;
use serde_json::json;

#[test]
fn forged_new_aid_offer_does_not_close_a_verified_attempt() {
    // spec: link-supervision/forged-offer-against-a-verified-attempt
    let mut w = World::connected();
    // No mailbox is open while the attempt is verified; the injection stands for a frame that
    // reaches the link anyway (a platform that ignored `close_mailbox`).
    let baby_id = "b".to_owned();
    let offer = |aid: &str| json!({"type":"sdp","aid":aid,"sdp":{"type":"offer","sdp":"v=0\r\nm=audio 9 X 1\r\na=sendonly\r\na=fingerprint:sha-256 AA\r\n"}});
    let handle = w.nodes[PARENT].link.live_attempt().unwrap();
    // From the real baby id with a brand-new aid, and from a stranger.
    for (from, aid) in [
        (baby_id.as_str(), "11111111111111111111111111111111"),
        ("stranger", "22222222222222222222222222222222"),
    ] {
        let m = w.mark(PARENT);
        w.inject_signal(PARENT, from, offer(aid));
        w.advance(500);
        assert_eq!(w.nodes[PARENT].link.live_attempt(), Some(handle));
        assert_eq!(w.state(PARENT), LinkState::Connected);
        assert_eq!(w.count_events(PARENT, m, is_failed), 0);
    }
    // A request_offer from the baby-side stranger must not touch the baby's verified attempt.
    let baby_handle = w.nodes[BABY].link.live_attempt().unwrap();
    for (from, aid) in [
        ("stranger", "33333333333333333333333333333333"),
        ("p", "44444444444444444444444444444444"),
    ] {
        let m = w.mark(BABY);
        w.inject_signal(BABY, from, json!({"type":"request_offer","aid":aid}));
        w.advance(500);
        assert_eq!(w.nodes[BABY].link.live_attempt(), Some(baby_handle));
        assert_eq!(w.state(BABY), LinkState::Connected);
        assert_eq!(w.count_events(BABY, m, is_failed), 0);
    }
}

#[test]
fn stranger_ice_and_answers_are_ignored() {
    let mut w = World::connected();
    let handle = w.nodes[BABY].link.live_attempt().unwrap();
    let ice = json!({"type":"ice","aid":"55555555555555555555555555555555","candidate":{"candidate":"c","sdpMid":"0","sdpMLineIndex":0}});
    let text = json!({"type":"signal","from":"stranger","payload":ice}).to_string();
    let actions = w.nodes[BABY]
        .link
        .handle(w.now, LinkInput::MailboxFrame { id: 0, bytes: text });
    assert!(
        !actions
            .iter()
            .any(|a| matches!(a, LinkAction::AddIceCandidate { .. }))
    );
    assert_eq!(w.nodes[BABY].link.live_attempt(), Some(handle));
}

// spec: pairing/reflected-proof
#[test]
fn reflected_proof_never_verifies_and_baby_stays_unverified() {
    // A parent-side attacker that holds the PSK (so its envelopes authenticate) answers the baby's
    // offer and reflects the baby's own proof back.
    let mut w = World::pair(&PSK_A, &PSK_A);
    let atk = w.add_impostor("attacker", Role::Parent, &PSK_A, 9);
    w.start(BABY, 1);
    w.advance(500);
    w.impostor_greets(atk, BABY);
    // No request comes from the attacker: the baby offers on its own after its grace period.
    w.advance(3_000);
    let h = w.nodes[BABY]
        .link
        .live_attempt()
        .expect("baby offers to the attacker");
    w.advance(100);
    // The baby's offer has been given the fake local description by the harness; answer it.
    let answer_sdp = format!(
        "v=0\r\nm=audio 9 X 1\r\na=recvonly\r\nm=audio 9 X 1\r\na=sendonly\r\na=fingerprint:sha-256 {}\r\n",
        colon_fingerprint(&"ab".repeat(32))
    );
    let offer_aid = w
        .sent_of(BABY, "sdp")
        .last()
        .and_then(|(m, _)| m["aid"].as_str().map(str::to_owned))
        .expect("the baby's offer names its attempt");
    let answer = json!({"type":"sdp","aid":"66666666666666666666666666666666","re":offer_aid,"sdp":{"type":"answer","sdp":answer_sdp}});
    w.impostor_says(atk, BABY, MessageClass::Description, &answer);
    let acts = w.nodes[BABY]
        .link
        .handle(w.now, LinkInput::AttemptDataOpen { attempt: h });
    let own_proof = acts
        .iter()
        .find_map(|a| match a {
            LinkAction::SendData { text, .. } => Some(text.clone()),
            _ => None,
        })
        .expect("baby sends its proof");
    let acts = w.nodes[BABY].link.handle(
        w.now,
        LinkInput::AttemptDataMessage {
            attempt: h,
            text: own_proof,
        },
    );
    assert!(acts
        .iter()
        .any(|a| matches!(a, LinkAction::Emit { event: LinkEvent::Failed { reason } } if reason == "pair_proof_mismatch")));
    assert_ne!(w.state(BABY), LinkState::Connected);
    assert!(
        !acts
            .iter()
            .any(|a| matches!(a, LinkAction::SendData { text, .. } if text.contains("heartbeat")))
    );
}

#[test]
fn mismatching_certificates_at_first_pairing_are_terminal_after_two_mismatches_on_both_sides() {
    // spec: link-supervision/certificate-mismatch-at-first-pairing
    // Both sides hold the PSK, but a man in the middle terminates DTLS: each reports a certificate
    // that the SDP does not commit to.
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.set_dtls(BABY, Dtls::Mismatch);
    w.set_dtls(PARENT, Dtls::Mismatch);
    w.start_both();
    w.advance(10_000);
    for n in [BABY, PARENT] {
        let s = w.status(n);
        assert_eq!(s.state, LinkState::FailedNeedsUser, "node {n}");
        assert_eq!(s.key.as_deref(), Some("pairing_key_mismatch"));
        assert_eq!(w.live_attempts(n), 0);
        assert_eq!(
            w.count_events(n, 0, failed("dtls_fingerprint_mismatch")),
            2,
            "exactly two consecutive mismatches"
        );
        assert_eq!(w.count_events(n, 0, is_security_warning), 0);
    }
    // Terminal means silent: no further attempts or signaling.
    let created = w.nodes[BABY].created.len();
    w.advance(60_000);
    assert_eq!(w.nodes[BABY].created.len(), created);
    // The user can stop (and later start again with a new code).
    w.stop(BABY);
    assert_eq!(w.state(BABY), LinkState::Stopped);
}

#[test]
fn devices_with_different_keys_never_confirm_a_session_and_start_no_attempt() {
    // spec: link-supervision/wrong-code-at-first-pairing
    // spec: link-supervision/stranger-in-the-room
    // Two devices that share a room but not the PSK (a wrongly scanned code in a relay that does not
    // separate rooms): their envelopes do not authenticate, so nothing is ever offered or proven.
    let mut w = World::pair(&PSK_A, &PSK_B);
    w.start_both();
    w.advance(70_000);
    for n in [BABY, PARENT] {
        let s = w.status(n);
        assert_eq!(s.state, LinkState::Connecting, "node {n}");
        assert!(s.key.is_none());
        assert!(s.level >= 2, "the silence still escalates");
        assert_eq!(s.cause.as_deref(), Some("peer_absent"));
        assert!(!w.nodes[n].link.peer_confirmed());
        assert!(w.nodes[n].created.is_empty(), "no attempt for node {n}");
        assert_eq!(w.count_events(n, 0, is_failed), 0);
        assert_eq!(w.count_events(n, 0, is_security_warning), 0);
        // Presence is all that was ever sent; no offer, request or stop leaked out.
        assert!(
            w.nodes[n].sent_signal_types.iter().all(|t| t == "here"),
            "{:?}",
            w.nodes[n].sent_signal_types
        );
    }
}

#[test]
fn spoofed_mismatch_after_pairing_is_not_terminal_and_slows_retries() {
    // spec: link-supervision/spoofed-mismatch-after-pairing
    let mut w = World::empty();
    // A baby that verified a pairing before but holds no parent secret (the first-pairing window:
    // nothing pinned yet), so any parent that holds the PSK is let through to the DTLS check.
    let mut baby_cfg = cfg(Role::Baby, &PSK_A);
    baby_cfg.paired_before = true;
    // ... and its first-pairing window is still open (the invite is valid until 2_000_000 s).
    baby_cfg.pin_window_until_s = Some(2_000_000);
    let baby = w.add_node(baby_cfg);
    let parent = w.add_node(cfg(Role::Parent, &PSK_A));
    // The outsider holds the PSK (it reads the invite) but terminates DTLS itself, so the baby
    // sees a certificate the SDP does not commit to. It never gives up on its side.
    let mut atk_cfg = cfg(Role::Parent, &PSK_A);
    atk_cfg.paired_before = true;
    let atk = w.add_node(atk_cfg);
    w.start(baby, 1);
    w.input(baby, LinkInput::WallClock { unix_s: 1_000_000 });
    w.advance(1_000);
    let m = w.mark(baby);
    let t0 = w.now;
    w.set_dtls(baby, Dtls::Mismatch);
    w.start(atk, 3);
    w.advance(120_000);

    let mismatches = w.count_events(baby, m, failed("dtls_fingerprint_mismatch"));
    let warnings = w.count_events(baby, m, security_warning("wrong_key_attempt"));
    assert!(mismatches >= 3, "mismatches: {mismatches}");
    assert_eq!(warnings, mismatches);
    assert_ne!(w.state(baby), LinkState::FailedNeedsUser);
    // Attempts after a mismatch are at least 15 s apart.
    let times: Vec<u64> = w.nodes[baby]
        .create_times
        .iter()
        .copied()
        .filter(|t| *t >= t0)
        .collect();
    // A request that crosses the baby's own offer replaces the attempt within the same instant.
    let mut episodes: Vec<u64> = Vec::new();
    for t in times {
        if episodes.last().is_none_or(|last| t - last > 1_000) {
            episodes.push(t);
        }
    }
    assert!(episodes.len() >= 4, "{episodes:?}");
    for pair in episodes.windows(2) {
        assert!(
            pair[1] - pair[0] >= 15_000,
            "attempts too close: {episodes:?}"
        );
    }
    // The outsider leaves; the real parent comes back and is verified once the hold expired.
    w.stop(atk);
    w.set_dtls(baby, Dtls::Honest);
    w.start(parent, 4);
    w.advance(40_000);
    assert_eq!(w.state(parent), LinkState::Connected);
}

#[test]
fn paired_before_makes_the_first_mismatch_non_terminal() {
    let mut c = cfg(Role::Baby, &PSK_A);
    c.paired_before = true;
    let mut w = World::empty();
    w.add_node(c);
    w.add_node(cfg(Role::Parent, &PSK_A));
    w.set_dtls(BABY, Dtls::Mismatch);
    w.set_dtls(PARENT, Dtls::Mismatch);
    w.start(BABY, 1);
    w.start(PARENT, 2);
    w.advance(120_000);
    assert_ne!(w.state(BABY), LinkState::FailedNeedsUser);
    // The parent never verified anything, so it still ends terminal after two mismatches.
    assert_eq!(w.state(PARENT), LinkState::FailedNeedsUser);
}

#[test]
fn baby_sdp_that_does_not_send_on_the_monitoring_line_fails_and_no_offer_leaves_the_device() {
    // spec: link-supervision/baby-sdp-would-receive-audio
    for direction in ["sendrecv", "recvonly", "inactive"] {
        let mut w = World::pair(&PSK_A, &PSK_A);
        w.nodes[BABY].baby_direction = direction;
        w.start(BABY, 1);
        w.start(PARENT, 2);
        w.advance(30_000);
        assert!(
            w.count_events(BABY, 0, failed("baby_sdp_bad_direction")) >= 1,
            "{direction}"
        );
        assert!(!w.nodes[BABY].sent_signal_types.iter().any(|t| t == "sdp"));
        assert_ne!(w.state(PARENT), LinkState::Connected);
        assert_ne!(w.state(BABY), LinkState::Connected);
        assert_ne!(w.state(BABY), LinkState::FailedNeedsUser);
    }
}

const OFFER_AID: &str = "1f2e3d4c5b6a79880918273645546372";

fn ice_for(aid: &str) -> Value {
    json!({"type":"ice","aid":aid,"candidate":{"candidate":"c","sdpMid":"0","sdpMLineIndex":0}})
}

fn add_ice_calls(actions: &[LinkAction]) -> usize {
    actions
        .iter()
        .filter(|a| matches!(a, LinkAction::AddIceCandidate { .. }))
        .count()
}

/// A hand-driven parent whose attempt for the baby's offer (`OFFER_AID`) is live and unverified.
fn parent_with_an_unverified_attempt() -> (Link, SealedPeer, u32) {
    let (mut link, _) = joined_link(Role::Parent, "p");
    let mut baby = SealedPeer::new(Role::Baby, &PSK_A, 21);
    handshake(&mut link, 3, &mut baby, "b");
    let offer = baby.say(
        MessageClass::Description,
        &json!({"type":"sdp","aid":OFFER_AID,
            "sdp":{"type":"offer","sdp":"v=0\r\nm=audio 9 X 1\r\na=sendonly\r\na=fingerprint:sha-256 AA\r\n"}}),
    );
    link.handle(4, signal_frame("b", &offer));
    let attempt = link.live_attempt().expect("parent created an attempt");
    (link, baby, attempt)
}

#[test]
fn ice_with_the_known_aid_is_accepted_only_from_the_real_peer() {
    // spec: link-supervision/known-aid-from-a-stranger
    let (mut link, mut baby, attempt) = parent_with_an_unverified_attempt();
    // A stranger holds no seal: the same candidate, in plain form, is dropped.
    let plain = json!({"type":"signal","from":"stranger","payload":ice_for(OFFER_AID)}).to_string();
    let acts = link.handle(
        10,
        LinkInput::MailboxFrame {
            id: 0,
            bytes: plain,
        },
    );
    assert_eq!(add_ice_calls(&acts), 0, "a stranger's candidate is dropped");
    assert_eq!(link.live_attempt(), Some(attempt));
    // Control: the same sealed candidate from the baby's client id is applied.
    let genuine = baby.say(MessageClass::Candidates, &ice_for(OFFER_AID));
    let acts = link.handle(12, signal_frame("b", &genuine));
    assert_eq!(
        add_ice_calls(&acts),
        1,
        "the real peer's candidate is applied"
    );
}

#[test]
fn ice_with_the_verified_aid_is_ignored_once_the_attempt_is_verified() {
    // spec: link-supervision/late-ice-after-verification
    // Control: while unverified, the real peer's candidate with this aid is applied.
    let (mut link, mut baby, _) = parent_with_an_unverified_attempt();
    let first = baby.say(MessageClass::Candidates, &ice_for(OFFER_AID));
    assert_eq!(
        add_ice_calls(&link.handle(10, signal_frame("b", &first))),
        1
    );
    // Verified attempts of the harness: plain frames from the real client ids. The mailbox is
    // closed while verified, so these never reach the attempt; the guard pins that.
    let mut w = World::connected();
    for (node, peer) in [(PARENT, "c1"), (BABY, "c2")] {
        let handle = w.nodes[node].link.live_attempt().expect("verified attempt");
        let before = w.nodes[node].attempt_log.len();
        w.inject_signal(node, peer, ice_for(OFFER_AID));
        w.advance(500);
        let new = &w.nodes[node].attempt_log[before..];
        assert_eq!(new.len(), 0, "node {node}: no attempt action at all");
        assert_eq!(w.nodes[node].link.live_attempt(), Some(handle));
        assert_eq!(w.state(node), LinkState::Connected);
    }
}

#[test]
fn an_unsealed_stop_notice_never_stops_a_verified_link() {
    // spec: link-supervision/unauthenticated-stop
    let mut w = World::connected();
    for (node, real_peer) in [(PARENT, "c1"), (BABY, "c2")] {
        let handle = w.nodes[node].link.live_attempt().expect("verified attempt");
        for from in ["stranger", real_peer] {
            let m = w.mark(node);
            w.inject_signal(node, from, json!({"type":"stop_notice"}));
            w.advance(500);
            assert_eq!(
                w.count_events(node, m, is_peer_stopped),
                0,
                "node {node} from {from}"
            );
            assert_eq!(w.nodes[node].link.live_attempt(), Some(handle));
            assert_eq!(w.state(node), LinkState::Connected);
        }
    }
}

#[test]
fn a_strangers_frame_with_a_fresh_aid_is_still_refused() {
    // spec: link-supervision/a-failed-attempt-is-never-resumed
    // The list of closed attempts only drops frames; a fresh `aid` is no credential.
    let fresh = "9e9e9e9e9e9e9e9e9e9e9e9e9e9e9e9e";
    let stranger = |payload: &Value| LinkInput::MailboxFrame {
        id: 0,
        bytes: json!({"type":"signal","from":"stranger","payload":payload}).to_string(),
    };
    // Parent: an unsealed offer and candidate with a never seen `aid`.
    let (mut link, _baby, attempt) = parent_with_an_unverified_attempt();
    for payload in [offer(fresh), ice_for(fresh)] {
        let acts = link.handle(10, stranger(&payload));
        assert!(!creates_attempt(&acts), "{payload}");
        assert_eq!(add_ice_calls(&acts), 0, "{payload}");
        assert_eq!(link.live_attempt(), Some(attempt), "{payload}");
    }
    // Baby: an unsealed answer that names the live attempt, with a fresh `aid` of its own.
    let (mut link, _parent, attempt, aid, t) = baby_waiting_for_an_answer();
    let acts = link.handle(t + 10, stranger(&answer(fresh, Some(&aid))));
    assert_eq!(applies_a_description(&acts), 0);
    assert_eq!(link.live_attempt(), Some(attempt));
}
