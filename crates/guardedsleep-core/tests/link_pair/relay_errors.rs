//! Relay errors, pairing mismatches and a peer or server that is not there: the exact values of
//! `link-supervision` ("Error classification", "Pairing mismatch handling", "Never give up while
//! monitoring").

use crate::common::*;
use crate::support::{advance_ms_to, joined_link};
use guardedsleep_core::invite::InviteMailbox;
use guardedsleep_core::link::{LinkAction, LinkEvent, LinkInput, LinkState};
use guardedsleep_core::mailbox::MailboxKind;
use guardedsleep_core::protocol::Role;
use serde_json::json;

fn relay_error(id: u32, code: &str) -> LinkInput {
    LinkInput::MailboxFrame {
        id,
        bytes: json!({"type":"error","code":code,"message":"x"}).to_string(),
    }
}

fn never_failed(w: &World, n: usize) -> bool {
    w.nodes[n].events.iter().all(|e| {
        !matches!(e, LinkEvent::Status { status } if status.state == LinkState::FailedNeedsUser)
    })
}

/// When node `n` asked the platform to open mailbox `id`.
fn open_times(w: &World, n: usize, id: u32) -> Vec<u64> {
    w.nodes[n]
        .other_mailbox_log
        .iter()
        .filter(|(_, a)| matches!(a, LinkAction::OpenMailbox { id: i, .. } if *i == id))
        .map(|(t, _)| *t)
        .collect()
}

/// Steps 1 ms at a time to `until` and returns the times at which `count` grew.
fn growth_times(w: &mut World, until: u64, count: impl Fn(&World) -> usize) -> Vec<u64> {
    let mut times = Vec::new();
    let mut seen = count(w);
    while w.now < until {
        w.advance_by(1, 1);
        let now = count(w);
        times.extend(std::iter::repeat_n(w.now, now.saturating_sub(seen)));
        seen = now;
    }
    times
}

fn gaps(times: &[u64]) -> Vec<u64> {
    times.windows(2).map(|p| p[1] - p[0]).collect()
}

/// A baby with the project server (mailbox 0, the fake relay) and an own relay (mailbox 1, which
/// the test answers by hand), and a parent on the project server only.
fn baby_with_project_and_own_relay() -> World {
    let mut w = World::empty();
    let mut c = cfg(Role::Baby, &PSK_A);
    c.mailboxes = ["wss://gs.project.test/signaling", "wss://own.test"]
        .map(|url| InviteMailbox {
            kind: MailboxKind::Relay,
            url: url.into(),
        })
        .to_vec();
    w.add_node(c);
    w.add_node(cfg(Role::Parent, &PSK_A));
    w
}

#[test]
fn an_outdated_own_relay_closes_only_its_mailbox_and_is_retried_every_30_s() {
    // spec: link-supervision/outdated-own-relay-while-the-project-server-works
    let mut w = baby_with_project_and_own_relay();
    w.start(BABY, 1);
    assert_eq!(
        open_times(&w, BABY, 1),
        vec![0],
        "both mailboxes open at the start"
    );
    for round in 0..3u64 {
        let refused = w.now;
        let m = w.nodes[BABY].other_mailbox_log.len();
        w.input(BABY, LinkInput::MailboxOpened { id: 1 });
        w.input(BABY, relay_error(1, "UNSUPPORTED_PROTOCOL"));
        let log = &w.nodes[BABY].other_mailbox_log[m..];
        assert!(
            log.iter()
                .any(|(_, a)| *a == LinkAction::CloseMailbox { id: 1 }),
            "round {round}: the own relay's mailbox closes"
        );
        advance_ms_to(&mut w, refused + 29_999);
        assert_eq!(
            open_times(&w, BABY, 1).len() as u64,
            round + 1,
            "29 999 ms: no retry"
        );
        advance_ms_to(&mut w, refused + 30_000);
        assert_eq!(
            open_times(&w, BABY, 1).last(),
            Some(&(refused + 30_000)),
            "30 000 ms"
        );
        // The project server's mailbox is neither closed nor reopened by it.
        assert!(
            !w.nodes[BABY]
                .attempt_log
                .iter()
                .any(|(_, a)| matches!(a, LinkAction::CloseAttempt { .. })),
            "round {round}"
        );
        assert_eq!(
            w.nodes[BABY].open_signaling_calls, 1,
            "round {round}: project mailbox untouched"
        );
        let s = w.status(BABY);
        assert_eq!(s.state, LinkState::Connecting, "round {round}");
        assert!(s.key.is_none());
        assert_ne!(
            s.cause.as_deref(),
            Some("update_required"),
            "round {round}: no hint"
        );
    }
    assert_eq!(w.count_events(BABY, 0, hint("update_required", true)), 0);
    // The parent arrives over the project server and the link is connected, hint-free.
    w.input(BABY, LinkInput::MailboxOpened { id: 1 });
    w.input(BABY, relay_error(1, "UNSUPPORTED_PROTOCOL"));
    w.start(PARENT, 2);
    w.advance(10_000);
    w.assert_both_connected();
    assert_eq!(w.status(BABY).cause, None);
    assert_eq!(w.count_events(BABY, 0, hint("update_required", true)), 0);
    assert!(never_failed(&w, BABY));
}

#[test]
fn after_a_loss_a_refusing_relay_leaves_a_sticky_hint_and_level_3_at_180_s_and_is_never_terminal() {
    // spec: link-supervision/relay-rejects-after-loss
    let mut w = World::connected();
    w.advance(3_000);
    w.reject_hello = true;
    w.set_net(BABY, false);
    w.advance(30_000);
    let last = w.status(PARENT).last_alive_ms.expect("last contact");
    assert_eq!(
        w.status(PARENT).cause.as_deref(),
        Some("update_required"),
        "sticky from the first refusal"
    );
    advance_ms_to(&mut w, last + 179_999);
    let s = w.status(PARENT);
    assert_eq!(
        (s.state.clone(), s.level),
        (LinkState::Reconnecting, 2),
        "179 999 ms"
    );
    assert_eq!(s.cause.as_deref(), Some("update_required"));
    advance_ms_to(&mut w, last + 180_000);
    let s = w.status(PARENT);
    assert_eq!(
        (s.state.clone(), s.level),
        (LinkState::Reconnecting, 3),
        "180 000 ms"
    );
    assert_eq!(s.cause.as_deref(), Some("update_required"));
    assert!(s.key.is_none());
    // Signaling is retried every 30 s, and the link stays alive and hinted for ten more minutes.
    let calls = |w: &World| w.nodes[PARENT].open_signaling_calls as usize;
    let opens = growth_times(&mut w, last + 600_000, calls);
    assert!(opens.len() >= 10, "{opens:?}");
    assert!(gaps(&opens).iter().all(|g| *g == 30_000), "{opens:?}");
    let s = w.status(PARENT);
    assert_eq!((s.state, s.level), (LinkState::Reconnecting, 3));
    assert_eq!(s.cause.as_deref(), Some("update_required"));
    assert!(never_failed(&w, PARENT) && never_failed(&w, BABY));
}

#[test]
#[ignore = "red: link-supervision 5.1 signal-target-required"]
fn signal_target_required_keeps_the_mailbox_open_changes_no_state_and_the_next_send_goes_out() {
    // spec: link-supervision/signal-target-required
    let (mut link, _) = joined_link(Role::Baby, "b");
    let before = link.status().cloned();
    let acts = link.handle(4, relay_error(0, "SIGNAL_TARGET_REQUIRED"));
    assert!(
        !acts.iter().any(|a| matches!(
            a,
            LinkAction::CloseMailbox { .. } | LinkAction::OpenMailbox { .. }
        )),
        "the mailbox stays open: {acts:?}"
    );
    assert_eq!(link.status().cloned(), before, "no state change");
    // The next send is the repeated `here` to the parent, 5 s after the first (at 3 ms).
    let mut sends: Vec<u64> = Vec::new();
    for now in 5..=5_003u64 {
        for a in link.handle(now, LinkInput::Tick) {
            assert!(!matches!(a, LinkAction::CloseMailbox { .. }), "at {now}");
            if matches!(&a, LinkAction::MailboxSend { frame, .. } if frame.contains("\"signal\"")) {
                sends.push(now);
            }
        }
    }
    assert_eq!(sends, vec![5_003], "delivered again on the next send");
}

#[test]
fn one_pairing_proof_mismatch_then_a_verified_attempt_is_connected_and_never_failed() {
    // spec: link-supervision/one-mismatch-then-success
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.nodes[PARENT].pair_proof = ProofFault::Corrupt;
    w.start_both();
    while w.count_events(BABY, 0, failed("pair_proof_mismatch")) == 0 {
        assert!(w.now < 30_000, "attempt 1 never failed the proof");
        w.advance_by(1, 1);
    }
    // Attempt 2 has not sent its proof yet: it is honest.
    w.nodes[PARENT].pair_proof = ProofFault::None;
    w.advance(60_000);
    w.assert_both_connected();
    assert_eq!(w.count_events(BABY, 0, failed("pair_proof_mismatch")), 1);
    assert!(never_failed(&w, BABY) && never_failed(&w, PARENT));
}

#[test]
fn two_mismatches_after_a_restart_with_paired_before_are_not_terminal_and_15_s_apart() {
    // spec: link-supervision/mismatch-after-a-restart
    let mut w = World::connected();
    w.advance(3_000);
    // The platform persisted `paired_before = true`: `restart` configures it.
    w.restart(BABY, 11);
    w.set_dtls(BABY, Dtls::Mismatch);
    let (m, t0) = (w.mark(BABY), w.now);
    w.advance(120_000);
    let mismatches = w.count_events(BABY, m, failed("dtls_fingerprint_mismatch"));
    assert!(mismatches >= 2, "mismatches: {mismatches}");
    assert_ne!(w.state(BABY), LinkState::FailedNeedsUser);
    assert!(never_failed(&w, BABY));
    // A request that crosses the baby's own offer replaces its attempt within the same second.
    let mut episodes: Vec<u64> = Vec::new();
    for t in w.nodes[BABY].create_times.iter().filter(|t| **t >= t0) {
        if episodes.last().is_none_or(|last| t - last > 1_000) {
            episodes.push(*t);
        }
    }
    assert!(episodes.len() >= 3, "{episodes:?}");
    assert!(gaps(&episodes).iter().all(|g| *g >= 15_000), "{episodes:?}");
}

#[test]
fn a_parent_alone_is_at_level_2_with_cause_peer_absent_at_60_s_and_level_3_at_180_s_and_never_failed()
 {
    // spec: link-supervision/peer-never-arrives
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(PARENT, 2);
    let start = w.now;
    advance_ms_to(&mut w, start + 59_999);
    assert_eq!(w.status(PARENT).level, 1, "59 999 ms");
    advance_ms_to(&mut w, start + 60_000);
    let s = w.status(PARENT);
    assert_eq!(s.level, 2, "60 000 ms");
    assert_eq!(s.cause.as_deref(), Some("peer_absent"));
    advance_ms_to(&mut w, start + 179_999);
    assert_eq!(w.status(PARENT).level, 2, "179 999 ms");
    advance_ms_to(&mut w, start + 180_000);
    assert_eq!(w.status(PARENT).level, 3, "180 000 ms");
    w.advance_by(480_000, 100);
    let s = w.status(PARENT);
    assert_eq!((s.state, s.level), (LinkState::Connecting, 3));
    assert_eq!(s.cause.as_deref(), Some("peer_absent"));
    assert!(never_failed(&w, PARENT));
}

#[test]
fn here_to_a_member_that_never_confirms_goes_out_after_5_s_15_s_60_s_and_then_every_5_minutes() {
    // spec: link-supervision/peer-never-arrives
    // The baby holds another key: it is in the room, but its `here` never authenticates.
    let mut w = World::pair(&PSK_B, &PSK_A);
    w.start_both();
    let heres = |w: &World| {
        let sent = &w.nodes[PARENT].sent_signal_types;
        sent.iter().filter(|t| *t == "here").count()
    };
    // The first `here` goes out when the baby's membership is announced, in the start itself.
    assert_eq!(heres(&w), 1);
    let mut times = vec![w.now];
    times.extend(growth_times(&mut w, 700_000, heres));
    assert!(times.len() >= 6, "{times:?}");
    assert_eq!(
        gaps(&times),
        vec![5_000, 15_000, 60_000, 300_000, 300_000],
        "{times:?}"
    );
    assert!(never_failed(&w, PARENT));
}

#[test]
fn an_unreachable_project_server_is_reopened_on_the_backoff_at_most_15_s_after_each_close() {
    // spec: link-supervision/project-server-unreachable
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.set_net(PARENT, false);
    w.start(PARENT, 2);
    let start = w.now;
    let calls = |w: &World| w.nodes[PARENT].open_signaling_calls as usize;
    let mut opens = growth_times(&mut w, start + 59_999, calls);
    assert_eq!(w.status(PARENT).level, 1, "59 999 ms");
    opens.extend(growth_times(&mut w, start + 60_000, calls));
    let s = w.status(PARENT);
    assert_eq!(s.level, 2, "60 000 ms");
    assert_eq!(s.cause.as_deref(), Some("server_unreachable"));
    opens.extend(growth_times(&mut w, start + 180_000, calls));
    assert_eq!(w.status(PARENT).level, 3);
    assert_eq!(
        w.status(PARENT).cause.as_deref(),
        Some("server_unreachable")
    );
    // The first open is at the start (not seen by the growth); the fake network reports each
    // failed open after 3 s, and the next open follows after 0, 1, 2, 4, 8, 15, 15, ... s.
    let mut all = vec![start];
    all.extend(opens);
    let waits: Vec<u64> = gaps(&all).iter().map(|g| g - 3_000).collect();
    assert_eq!(
        &waits[..7],
        &[0, 1_000, 2_000, 4_000, 8_000, 15_000, 15_000],
        "{waits:?}"
    );
    assert!(waits.iter().all(|wait| *wait <= 15_000), "{waits:?}");
    assert!(never_failed(&w, PARENT));
}
