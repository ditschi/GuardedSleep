//! The signaling server, its refusals and the recovery of attempts.

use crate::common::*;
use guardedsleep_core::link::{Link, LinkAction, LinkConfig, LinkEvent, LinkInput, LinkState};
use guardedsleep_core::protocol::Role;
use serde_json::json;

#[test]
fn server_restart_while_connected_changes_no_state_and_signaling_returns() {
    let mut w = World::connected();
    let m = w.mark(PARENT);
    let attempts = w.nodes[BABY].created.len();
    w.server_restart();
    w.advance(10_000);
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(
        w.count_events(PARENT, m, |e| matches!(e, LinkEvent::Status { .. })),
        0,
        "no status change at all"
    );
    assert_eq!(w.nodes[BABY].created.len(), attempts, "no new attempt");
    // The mailboxes are closed while verified: a restart of the server is invisible.
    assert_eq!(
        w.nodes[BABY].open_signaling_calls, 1,
        "baby does not reconnect"
    );
    assert!(w.client_id(BABY).is_none() && w.client_id(PARENT).is_none());
    // On loss the mailboxes return at once and the pair recovers through the restarted server.
    w.outage(BABY, 30_000, 20_000);
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert_eq!(w.state(PARENT), LinkState::Connected);
}

#[test]
fn server_restart_while_disconnected_recovers() {
    let mut w = World::connected();
    w.set_net(BABY, false);
    w.advance(40_000);
    w.server_restart();
    w.set_net(BABY, true);
    w.advance(30_000);
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert_eq!(w.state(PARENT), LinkState::Connected);
}

#[test]
fn baby_taken_is_retried_until_the_stale_socket_is_gone() {
    // spec: link-supervision/stale-baby-socket
    let mut w = World::pair(&PSK_A, &PSK_A);
    let ghost = w.add_ghost_baby();
    w.start(BABY, 1);
    w.start(PARENT, 2);
    w.advance(12_000);
    assert!(
        w.nodes[BABY].open_signaling_calls >= 4,
        "retries with backoff"
    );
    assert_ne!(w.state(BABY), LinkState::FailedNeedsUser);
    assert_ne!(w.state(BABY), LinkState::Connected);
    w.remove_ghost(ghost);
    w.advance(30_000);
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert_eq!(w.state(PARENT), LinkState::Connected);
}

#[test]
fn parent_cap_is_retryable_too() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    let second = w.add_node(cfg(Role::Parent, &PSK_A));
    w.start(PARENT, 2);
    w.start(second, 3);
    w.start(BABY, 1);
    w.advance(15_000);
    assert_ne!(w.state(second), LinkState::FailedNeedsUser);
    assert!(w.nodes[second].open_signaling_calls >= 2);
}

fn error_text(code: &str) -> LinkInput {
    LinkInput::MailboxFrame {
        id: 0,
        bytes: json!({"type":"error","code":code,"message":"x",
        })
        .to_string(),
    }
}

/// A link whose first `hello` is answered with `UNSUPPORTED_PROTOCOL`; the mailbox gets closed.
fn link_refused_at_hello(c: LinkConfig) -> Link {
    let mut link = Link::new(c).unwrap();
    link.handle(0, LinkInput::Start { entropy: 1 });
    link.handle(1, LinkInput::MailboxOpened { id: 0 });
    let acts = link.handle(2, error_text("UNSUPPORTED_PROTOCOL"));
    assert!(acts.contains(&LinkAction::CloseMailbox { id: 0 }));
    link
}

#[test]
fn unsupported_protocol_as_the_reply_to_hello_is_terminal() {
    // spec: link-supervision/every-relay-refuses-at-first-pairing
    let link = link_refused_at_hello(cfg(Role::Baby, &PSK_A));
    let s = link.status().unwrap();
    assert_eq!(s.state, LinkState::FailedNeedsUser);
    assert_eq!(s.key.as_deref(), Some("update_required"));
}

#[test]
fn forged_unsupported_protocol_after_welcome_does_nothing_destructive() {
    // Not yet verified: joined but no peer.
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    w.advance(500);
    w.input(BABY, error_text("UNSUPPORTED_PROTOCOL"));
    assert_eq!(w.state(BABY), LinkState::Connecting);
    assert!(w.status(BABY).key.is_none());

    // Verified: the live attempt, the state and the signaling socket are untouched.
    let mut w = World::connected();
    let handle = w.nodes[PARENT].link.live_attempt().unwrap();
    let opens = w.nodes[PARENT].open_signaling_calls;
    let m = w.mark(PARENT);
    w.input(PARENT, error_text("UNSUPPORTED_PROTOCOL"));
    w.advance(5_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.nodes[PARENT].link.live_attempt(), Some(handle));
    assert_eq!(w.nodes[PARENT].open_signaling_calls, opens);
    assert_eq!(w.status(PARENT).cause, None);
    assert_eq!(w.count_events(PARENT, m, is_failed), 0);
}

#[test]
fn unsupported_protocol_on_reconnect_keeps_a_verified_link_and_leaves_a_sticky_hint() {
    let mut w = World::connected();
    let handle = w.nodes[PARENT].link.live_attempt().unwrap();
    w.reject_hello = true;
    w.server_restart();
    w.advance(10_000);
    // Media does not need the relay, and no mailbox is open while verified, so the rejected
    // `hello` never happens: still connected on the same attempt, with no hint yet.
    for n in [BABY, PARENT] {
        let s = w.status(n);
        assert_eq!(s.state, LinkState::Connected, "node {n}");
        assert_eq!(s.cause, None, "node {n}");
        assert!(s.key.is_none());
    }
    assert_eq!(w.nodes[PARENT].link.live_attempt(), Some(handle));

    // Once the verified attempt is gone the link stays running and keeps escalating: a relay
    // that answers hello with UNSUPPORTED_PROTOCOL cannot silence the alarm.
    w.set_net(BABY, false);
    let m = w.mark(PARENT);
    w.advance(200_000);
    let s = w.status(PARENT);
    assert_eq!(s.state, LinkState::Reconnecting);
    assert!(s.key.is_none());
    assert_eq!(s.level, 3);
    assert_eq!(s.cause.as_deref(), Some("update_required"));
    assert_eq!(w.count_events(PARENT, m, is_link_lost), 1);
}

#[test]
fn unsupported_protocol_retries_signaling_on_the_long_backoff_for_a_verified_link() {
    let mut w = World::connected();
    w.set_net(BABY, false);
    w.advance(27_000);
    w.reject_hello = true;
    w.server_restart();
    w.advance(5_000);
    let opens = w.nodes[PARENT].open_signaling_calls;
    w.advance(20_000);
    assert_eq!(
        w.nodes[PARENT].open_signaling_calls, opens,
        "no retry before 30 s"
    );
    w.advance(15_000);
    assert!(w.nodes[PARENT].open_signaling_calls > opens);
    assert_ne!(w.state(PARENT), LinkState::FailedNeedsUser);
}

#[test]
fn unsupported_protocol_is_never_terminal_for_a_paired_before_link() {
    for role in [Role::Baby, Role::Parent] {
        let mut c = cfg(role, &PSK_A);
        c.paired_before = true;
        let mut link = link_refused_at_hello(c);
        let s = link.status().unwrap();
        assert_eq!(s.state, LinkState::Connecting, "{role:?}");
        assert_eq!(s.cause.as_deref(), Some("update_required"));
        // The outage keeps escalating from the start of the run.
        link.handle(70_000, LinkInput::Tick);
        assert!(link.status().unwrap().level >= 2);
    }
}

#[test]
fn stale_signaling_socket_is_detected_after_35_seconds_without_traffic() {
    let mut w = World::connected();
    // The path dies silently: server messages stop arriving but no close is reported.
    let opens = w.nodes[BABY].open_signaling_calls;
    w.nodes[BABY].net_up = false;
    w.advance(19_000);
    assert_eq!(
        w.nodes[BABY].open_signaling_calls, opens,
        "no pong for < 20 s is fine"
    );
    w.advance(20_000);
    assert!(
        w.nodes[BABY].open_signaling_calls > opens,
        "reopened after the dead timeout"
    );
}

#[test]
fn request_offer_after_parent_restart() {
    let mut w = World::connected();
    w.advance(3_000);
    let t0 = w.now;
    w.restart(PARENT, 99);
    // The baby holds no mailbox while its attempt is verified, so the restarted parent cannot ask
    // for an offer yet: it waits in the room until the baby's liveness timeout reopens the baby's
    // mailbox.
    w.advance(40_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.state(BABY), LinkState::Connected);
    // The baby kept its verified attempt until liveness fired (<= 25 s after the last message),
    // then re-offered without further delay.
    let baby_new = *w.nodes[BABY].create_times.last().unwrap();
    assert!(
        baby_new - t0 <= 27_000,
        "re-offered after {} ms",
        baby_new - t0
    );
    assert_eq!(w.count_events(PARENT, 0, is_failed), 0);
}

#[test]
fn baby_without_live_attempt_answers_request_offer_immediately() {
    let mut w = World::connected();
    // Both attempts die (baby offline > 30 s, pc failed); the parent keeps requesting.
    w.set_net(BABY, false);
    w.advance(50_000);
    w.set_net(BABY, true);
    let t = w.now;
    w.advance(10_000);
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert!(*w.nodes[BABY].create_times.last().unwrap() - t <= 20_000);
}

#[test]
fn baby_restart_is_recovered_by_the_parent() {
    let mut w = World::connected();
    w.restart(BABY, 77);
    w.advance(60_000);
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert_eq!(w.state(PARENT), LinkState::Connected);
}

#[test]
fn network_available_retries_immediately_and_resets_backoff() {
    let mut w = World::blocked_media();
    w.advance(100_000);
    let before = w.nodes[BABY].created.len();
    let t = w.now;
    w.block_media = false;
    w.input(BABY, LinkInput::NetworkAvailable);
    w.input(PARENT, LinkInput::NetworkAvailable);
    w.advance(3_000);
    assert!(w.nodes[BABY].created.len() > before, "fresh attempt at {t}");
    assert_eq!(w.state(BABY), LinkState::Connected);
}

#[test]
fn media_blocked_cause_after_three_failed_attempts() {
    // spec: link-supervision/media-blocked
    let mut w = World::blocked_media();
    w.advance(70_000);
    assert!(
        w.nodes[BABY].created.len() >= 3,
        "three unverified attempts"
    );
    assert_alarm_cause(&w, "media_blocked");
}

/// The parent's alarm is raised and its cause hint is `cause`.
fn assert_alarm_cause(w: &World, cause: &str) {
    let s = w.status(PARENT);
    assert!(s.level >= 2);
    assert_eq!(s.cause.as_deref(), Some(cause));
}

#[test]
fn peer_absent_and_server_unreachable_cause_hints() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(PARENT, 2);
    w.advance(65_000);
    let s = w.status(PARENT);
    assert_eq!(s.state, LinkState::Connecting);
    assert_alarm_cause(&w, "peer_absent");

    let mut w = World::pair(&PSK_A, &PSK_A);
    w.set_net(PARENT, false);
    w.start(PARENT, 2);
    w.advance(65_000);
    assert_alarm_cause(&w, "server_unreachable");
}

#[test]
fn backoff_between_failed_attempts_follows_the_schedule() {
    // spec: link-supervision/backoff-schedule
    // The parent confirmed its session and then hung: every offer goes unanswered and times out
    // after 20 s. (A parent that never confirms gets no offer at all.)
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(PARENT, 2);
    w.advance(1_000);
    w.start(BABY, 1);
    while !w.nodes[BABY].link.peer_confirmed() {
        w.advance_by(50, 50);
    }
    w.nodes[PARENT].alive = false;
    w.advance_by(260_000, 100);
    // A request that crosses the baby's own offer replaces that attempt within the same instant.
    let mut t: Vec<u64> = Vec::new();
    for c in &w.nodes[BABY].create_times {
        if t.last().is_none_or(|last| c - last > 1_000) {
            t.push(*c);
        }
    }
    assert!(t.len() >= 8, "{t:?}");
    // Each attempt lives 20 s; gaps after failure are 0, 1, 2, 4, 8, 15, 15, ...
    let gaps: Vec<u64> = t.windows(2).map(|p| p[1] - p[0] - 20_000).collect();
    let expected = [0u64, 1_000, 2_000, 4_000, 8_000, 15_000, 15_000];
    assert!(gaps.len() >= expected.len(), "gaps {gaps:?}");
    for (g, e) in gaps.iter().zip(expected) {
        assert!(*g >= e && *g <= e + 600, "gaps {gaps:?}");
    }
}
