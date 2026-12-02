//! The confirmation handshake and the size of the sealed descriptions.

use crate::common::*;
use crate::support::joined_link;
use guardedsleep_core::envelope::MessageClass;
use guardedsleep_core::link::{Link, LinkAction, LinkInput, LinkState};
use guardedsleep_core::protocol::Role;
use serde_json::{Value, json};

/// A baby `Link` in a room with a parent member "p", joined and waiting for its `here`.
fn baby_with_a_parent_member() -> (Link, SealedPeer, Value) {
    let (link, acts) = joined_link(Role::Baby, "b");
    let here = signals_in(&acts)
        .into_iter()
        .find(|(to, _)| to == "p")
        .expect("the baby announces itself to the parent member")
        .1;
    (link, SealedPeer::new(Role::Parent, &PSK_A, 21), here)
}

#[test]
fn a_lost_confirming_echo_is_repaired_by_repeating_the_pending_challenge() {
    // spec: link-supervision/parent-session-not-confirmed-yet
    let (mut link, mut parent, here) = baby_with_a_parent_member();
    // The parent answers the baby's `here` with a challenge; the baby answers with its own
    // challenge and the echo of the parent's.
    let (_, r1) = parent.accept(3, &here).unwrap();
    let acts = link.handle(4, signal_frame("p", &r1.expect("a challenge")));
    let second = signals_in(&acts)
        .into_iter()
        .next()
        .expect("baby replies")
        .1;
    // The parent confirms the baby and echoes; that echo is lost.
    let (opened, lost_echo) = parent.accept(4, &second).unwrap();
    assert!(opened.confirmed && lost_echo.is_some());
    assert!(!link.peer_confirmed(), "the baby never saw the echo");
    // Nothing repeats too early, and no attempt starts while the baby has not seen the echo...
    let early = link.handle(4_000, LinkInput::Tick);
    assert!(signals_in(&early).is_empty());
    assert!(!creates_attempt(&early));
    // ...and after 5 s the baby sends its `here` again, with the challenge it still waits on.
    let acts = link.handle(5_003, LinkInput::Tick);
    assert!(!creates_attempt(&acts));
    let repeats = signals_in(&acts);
    assert_eq!(repeats.len(), 2, "a plain here and the pending challenge");
    let mut echoed = None;
    for (_, payload) in &repeats {
        if let Ok((_, Some(reply))) = parent.accept(5_003, payload) {
            echoed = Some(reply);
        }
    }
    let echo = echoed.expect("the confirmed parent echoes again");
    assert!(!creates_attempt(
        &link.handle(5_100, signal_frame("p", &echo))
    ));
    assert!(link.peer_confirmed());
    // The parent now asks for an offer; the attempt starts within 1 s of the echo.
    let started = asks_for_an_offer(&mut link, &mut parent, "p", 5_200);
    assert!(started, "an attempt starts within 1 s of the echo");
}

/// The parent client `from` sends `request_offer` at `at` ms; true when an attempt is created
/// by then or within the following second of ticks.
fn asks_for_an_offer(link: &mut Link, peer: &mut SealedPeer, from: &str, at: u64) -> bool {
    let ask = peer.say(
        MessageClass::Control,
        &json!({"type":"request_offer","aid":REQUEST_AID}),
    );
    let mut started = creates_attempt(&link.handle(at, signal_frame(from, &ask)));
    for t in (at + 300..=at + 900).step_by(500) {
        started |= creates_attempt(&link.handle(t, LinkInput::Tick));
    }
    started
}

const REQUEST_AID: &str = "0a0b0c0d0e0f10111213141516171819";

fn creates_attempt(acts: &[LinkAction]) -> bool {
    acts.iter()
        .any(|a| matches!(a, LinkAction::CreateAttempt { .. }))
}

fn members(peers: &[(&str, &str)]) -> LinkInput {
    let peers: Vec<Value> = peers
        .iter()
        .map(|(id, role)| json!({"clientId":id,"role":role}))
        .collect();
    LinkInput::MailboxFrame {
        id: 0,
        bytes: json!({"type":"members","peers":peers}).to_string(),
    }
}

#[test]
fn an_offer_waits_for_the_new_parent_client_to_confirm_its_session() {
    // spec: link-supervision/parent-client-left-the-room
    let (mut link, _) = joined_link(Role::Baby, "b");
    let mut first = SealedPeer::new(Role::Parent, &PSK_A, 21);
    handshake(&mut link, 3, &mut first, "p");
    assert!(link.peer_confirmed());
    // Control: with `p` still in the room the baby offers unasked within its grace period.
    let (mut control, _) = joined_link(Role::Baby, "b");
    handshake(
        &mut control,
        3,
        &mut SealedPeer::new(Role::Parent, &PSK_A, 21),
        "p",
    );
    assert!(
        (500..=10_000)
            .step_by(500)
            .any(|t| creates_attempt(&control.handle(t, LinkInput::Tick))),
        "the control baby offers unasked"
    );
    // Client `p` leaves; another parent client `p2` is in the room without a confirmed session.
    let acts = link.handle(100, members(&[("b", "baby"), ("p2", "parent")]));
    assert!(!creates_attempt(&acts));
    for t in (500..=10_000).step_by(500) {
        let acts = link.handle(t, LinkInput::Tick);
        assert!(
            !creates_attempt(&acts),
            "no offer for an unconfirmed client at {t} ms"
        );
    }
    // `p2` confirms its session with `here`; the offer follows within 1 s.
    let mut second = SealedPeer::new(Role::Parent, &PSK_A, 22);
    let acts = handshake(&mut link, 10_100, &mut second, "p2");
    let started = creates_attempt(&acts) || asks_for_an_offer(&mut link, &mut second, "p2", 10_200);
    assert!(started, "an offer follows within 1 s of the new session");
}

#[test]
fn a_member_that_never_answers_gets_presence_on_a_backoff_and_no_attempt() {
    // spec: link-supervision/member-that-never-answers
    let (mut link, _silent, _) = baby_with_a_parent_member();
    let mut sent_at = Vec::new();
    for t in (500..400_000).step_by(500) {
        let acts = link.handle(t, LinkInput::Tick);
        if !signals_in(&acts).is_empty() {
            sent_at.push(t);
        }
        // The relay answers every ping, so the mailbox stays alive.
        link.handle(
            t,
            LinkInput::MailboxFrame {
                id: 0,
                bytes: json!({"type":"pong"}).to_string(),
            },
        );
        assert!(
            !creates_attempt(&acts),
            "no attempt for a member that never confirmed"
        );
    }
    // 5 s, 15 s and 60 s after the first, then every 5 minutes.
    let gaps: Vec<u64> = sent_at.windows(2).map(|p| p[1] - p[0]).collect();
    assert_eq!(gaps, vec![15_000, 60_000, 300_000], "{sent_at:?}");
}

#[test]
fn browser_sized_descriptions_fit_their_envelope_class() {
    // Measured in Chrome 152 (audio sendonly plus a DataChannel, four host candidates in the SDP):
    // the offer message is 1,940 bytes without and 2,460 with candidates. The class holds 4,026.
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.nodes[BABY].sdp_pad = 2_300;
    w.nodes[PARENT].sdp_pad = 1_900;
    w.connect_pair();
    let sizes: Vec<usize> = w
        .sent_of(BABY, "sdp")
        .iter()
        .chain(w.sent_of(PARENT, "sdp").iter())
        .map(|(m, _)| m.to_string().len())
        .collect();
    assert!(sizes.iter().any(|n| *n > 2_300), "{sizes:?}");
    assert!(sizes.iter().all(|n| *n < 4_026), "{sizes:?}");
}

#[test]
fn an_sdp_that_does_not_fit_its_class_is_never_sent_and_never_truncated() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.nodes[BABY].sdp_pad = 4_100;
    w.start(BABY, 1);
    w.start(PARENT, 2);
    w.advance(30_000);
    assert!(w.count_events(BABY, 0, failed("signal_oversized")) >= 1);
    assert!(w.sent_of(BABY, "sdp").is_empty());
    assert_ne!(w.state(BABY), LinkState::Connected);
    assert_ne!(w.state(PARENT), LinkState::Connected);
}

/// The decrypted messages of type `ty` among the signals `acts` send to `to`.
fn sent_messages(acts: &[LinkAction], to: &str, ty: &str) -> Vec<Value> {
    let key = seal_key(&PSK_A).expect("psk");
    signals_in(acts)
        .into_iter()
        .filter(|(target, _)| target == to)
        .filter_map(|(_, payload)| decode_message(&key, &payload))
        .filter(|m| m["type"] == ty)
        .collect()
}

#[test]
fn an_offer_answering_an_older_request_gets_a_fresh_aid() {
    // spec: link-supervision/offer-answers-an-older-request
    let (mut link, _) = joined_link(Role::Parent, "p");
    let mut baby = SealedPeer::new(Role::Baby, &PSK_A, 21);
    let acts = handshake(&mut link, 3, &mut baby, "b");
    let requests = sent_messages(&acts, "b", "request_offer");
    assert_eq!(requests.len(), 1, "one open request, r2");
    let r2 = requests[0]["aid"].as_str().expect("request aid").to_owned();
    let (r1, offer_aid) = ("1111111111111111111111111111111a", OFFER_AID);
    assert_ne!(r1, r2);
    let offer = baby.say(
        MessageClass::Description,
        &json!({"type":"sdp","aid":offer_aid,"re":r1,
            "sdp":{"type":"offer","sdp":"v=0\r\nm=audio 9 X 1\r\na=sendonly\r\nm=audio 9 X 1\r\na=recvonly\r\na=fingerprint:sha-256 AA\r\n"}}),
    );
    let acts = link.handle(4, signal_frame("b", &offer));
    assert!(
        creates_attempt(&acts),
        "the parent builds an attempt for the offer"
    );
    let attempt = link.live_attempt().expect("live attempt");
    let acts = link.handle(
        5,
        LinkInput::AttemptLocalDescription {
            attempt,
            sdp_type: "answer".into(),
            sdp: "v=0\r\nm=audio 9 X 1\r\na=recvonly\r\nm=audio 9 X 1\r\na=inactive\r\na=fingerprint:sha-256 BB\r\n".into(),
        },
    );
    let answers = sent_messages(&acts, "b", "sdp");
    assert_eq!(answers.len(), 1, "{acts:?}");
    let aid = answers[0]["aid"].as_str().expect("answer aid");
    assert_ne!(aid, r2, "the attempt does not take the open request's id");
    assert_ne!(aid, r1);
}

const OFFER_AID: &str = "1f2e3d4c5b6a79880918273645546372";
