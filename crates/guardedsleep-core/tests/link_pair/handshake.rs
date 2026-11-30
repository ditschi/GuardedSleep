//! The confirmation handshake and the size of the sealed descriptions.

use crate::common::*;
use crate::support::joined_link;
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
    // Nothing repeats too early...
    assert!(signals_in(&link.handle(4_000, LinkInput::Tick)).is_empty());
    // ...and after 5 s the baby sends its `here` again, with the challenge it still waits on.
    let acts = link.handle(5_003, LinkInput::Tick);
    let repeats = signals_in(&acts);
    assert_eq!(repeats.len(), 2, "a plain here and the pending challenge");
    let mut echoed = None;
    for (_, payload) in &repeats {
        if let Ok((_, Some(reply))) = parent.accept(5_003, payload) {
            echoed = Some(reply);
        }
    }
    let echo = echoed.expect("the confirmed parent echoes again");
    link.handle(5_100, signal_frame("p", &echo));
    assert!(link.peer_confirmed());
}

#[test]
fn a_member_that_never_answers_gets_presence_on_a_backoff_and_no_attempt() {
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
            !acts
                .iter()
                .any(|a| matches!(a, LinkAction::CreateAttempt { .. })),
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
