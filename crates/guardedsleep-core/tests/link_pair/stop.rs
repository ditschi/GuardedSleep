//! A deliberate stop, its acknowledgement and stored or forged stop notices.

use crate::common::*;
use guardedsleep_core::envelope::MessageClass;
use guardedsleep_core::link::{LinkInput, LinkState};
use guardedsleep_core::protocol::Role;
use serde_json::{Value, json};

#[test]
fn baby_stop_is_peer_stopped_for_the_parent_not_an_outage() {
    // spec: link-supervision/baby-is-stopped-on-purpose
    let mut w = World::connected();
    w.advance(3_000);
    let m = w.mark(PARENT);
    w.stop(BABY);
    assert_eq!(w.state(BABY), LinkState::Stopped);
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
    w.advance(300_000);
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
    assert_eq!(w.status(PARENT).level, 0);
    assert_eq!(w.count_events(PARENT, m, is_peer_stopped), 1);
    assert_eq!(w.count_events(PARENT, m, is_link_lost), 0);
    assert_eq!(w.nodes[PARENT].max_level, 0);
    // No attempts are made against a peer that announced it left.
    let created = w.nodes[PARENT].created.len();
    w.advance(30_000);
    assert_eq!(w.nodes[PARENT].created.len(), created);
    // Starting the baby again returns the parent to connected without an alarm.
    w.start(BABY, 8);
    w.advance(20_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert_eq!(w.count_events(PARENT, m, is_link_lost), 0);
    assert_eq!(w.count_events(PARENT, m, is_restored), 0);
}

#[test]
fn parent_stop_is_peer_stopped_for_the_baby_not_an_outage() {
    // spec: link-supervision/parent-is-stopped-on-purpose
    let mut w = World::connected();
    w.advance(3_000);
    let m = w.mark(BABY);
    w.stop(PARENT);
    assert_eq!(w.state(BABY), LinkState::PeerStopped);
    w.advance(300_000);
    assert_eq!(w.state(BABY), LinkState::PeerStopped);
    assert_eq!(w.status(BABY).level, 0);
    assert_eq!(w.count_events(BABY, m, is_peer_stopped), 1);
    assert_eq!(w.count_events(BABY, m, is_link_lost), 0);
    w.start(PARENT, 9);
    w.advance(20_000);
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert_eq!(w.state(PARENT), LinkState::Connected);
}

#[test]
fn a_crash_is_an_outage_not_a_stop() {
    let mut w = World::connected();
    w.nodes[BABY].alive = false;
    w.advance(90_000);
    assert_eq!(w.state(PARENT), LinkState::Reconnecting);
    assert!(w.status(PARENT).level >= 2);
}

/// The sealed stop that `node` would put on the relay when it stops on purpose, taken straight
/// from the core so that nothing else (the DataChannel notice, the socket close) reaches the peer.
/// The node is stopped afterwards.
fn stop_envelope(w: &mut World, node: usize) -> Value {
    let acts = w.nodes[node].link.handle(w.now, LinkInput::Stop);
    let stops: Vec<_> = signals_in(&acts)
        .into_iter()
        .filter(|(_, p)| {
            seal_key(&psk_of(w, node))
                .and_then(|k| decode_message(&k, p))
                .is_some_and(|m| m["type"] == "stop_notice")
        })
        .collect();
    assert_eq!(stops.len(), 1, "exactly one stop on the relay");
    stops[0].1.clone()
}

/// A pair that verified and then lost the baby's attempt without losing the network: both devices
/// reopen their mailboxes (they were closed while verified) and are back in the room with the
/// peer's session confirmed, so a sealed stop can be taken from the baby's relay traffic.
fn pair_with_open_mailboxes() -> World {
    let mut w = World::connected();
    let handle = w.nodes[BABY].link.live_attempt().unwrap();
    // New attempts cannot verify, so the mailboxes stay open.
    w.block_media = true;
    w.input(
        BABY,
        LinkInput::AttemptPcState {
            attempt: handle,
            state: "failed".into(),
        },
    );
    w.advance(1_000);
    assert!(w.client_id(BABY).is_some(), "the baby is back in the room");
    assert!(w.nodes[BABY].link.peer_confirmed());
    w.block_media = false;
    w
}

fn psk_of(w: &World, node: usize) -> Vec<u8> {
    guardedsleep_core::pairing::decode_psk(&w.nodes[node].cfg.psk_b64url).unwrap()
}

/// Baby unreachable for long enough that the parent has no live attempt but still sees the baby in
/// the room.
fn parent_without_attempt() -> World {
    let mut w = World::connected();
    w.set_net(BABY, false);
    w.advance(27_000);
    assert_eq!(w.state(PARENT), LinkState::Reconnecting);
    assert_eq!(w.nodes[PARENT].link.live_attempt(), None);
    w
}

#[test]
fn a_real_stop_over_signaling_reaches_a_parent_that_lost_its_attempt() {
    let mut w = parent_without_attempt();
    w.set_net(BABY, true);
    // The baby's mailbox was closed while it was verified and reopened on the loss; it needs a
    // moment to be back in the room with the parent's session confirmed.
    w.advance(20_000);
    w.stop(BABY);
    w.advance(500);
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
    assert_eq!(w.live_attempts(PARENT), 0);
}

#[test]
fn a_verified_link_holds_no_mailbox_and_the_stop_goes_over_the_data_channel() {
    let mut w = World::connected();
    // Both mailboxes were closed when the attempt became a link (design section 1).
    for n in [BABY, PARENT] {
        assert!(w.client_id(n).is_none(), "node {n} is not in the room");
        assert_eq!(
            w.nodes[n].open_signaling_calls, 1,
            "node {n} never reconnects"
        );
    }
    w.advance(120_000);
    for n in [BABY, PARENT] {
        assert_eq!(w.nodes[n].open_signaling_calls, 1, "node {n}");
    }
    // A deliberate stop reaches the parent over the DataChannel only: no mailbox is open.
    let m = w.mark(PARENT);
    let before = w.server_signal_log.len();
    w.stop(BABY);
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
    assert_eq!(
        w.server_signal_log.len(),
        before,
        "nothing went over a mailbox"
    );
    assert_eq!(w.count_events(PARENT, m, is_peer_stopped), 1);
    // Entering `peer_stopped` reopens the parent's mailbox: it has to hear the baby's next session.
    w.advance(2_000);
    assert!(w.client_id(PARENT).is_some());
    w.advance(120_000);
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
    assert_eq!(w.count_events(PARENT, m, is_link_lost), 0);
}

#[test]
fn acknowledging_a_deliberate_baby_stop_stops_the_parent() {
    // spec: link-supervision/baby-stopped-on-purpose
    let mut w = World::connected();
    w.stop(BABY);
    w.advance(3_000);
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
    w.input(PARENT, LinkInput::AcknowledgePeerStopped);
    assert_eq!(w.state(PARENT), LinkState::Stopped);
    w.advance(60_000);
    assert_eq!(w.state(PARENT), LinkState::Stopped);
}

#[test]
fn an_acknowledgment_while_the_restarted_babys_attempt_is_in_progress_keeps_monitoring() {
    // spec: link-supervision/baby-restarted-before-the-tap-failure
    let mut w = World::connected();
    w.stop(BABY);
    w.advance(3_000);
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
    // The parent never learns the remote certificate, so the restarted baby's new attempt is
    // built but stays unverified.
    w.set_dtls(PARENT, Dtls::Silent);
    w.start(BABY, 9);
    w.advance(2_000);
    assert_eq!(w.live_attempts(PARENT), 1, "the new attempt is in progress");
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
    w.input(PARENT, LinkInput::AcknowledgePeerStopped);
    assert_ne!(w.state(PARENT), LinkState::Stopped);
    assert_eq!(w.live_attempts(PARENT), 1);
}

#[test]
fn a_stale_peer_stopped_acknowledgment_keeps_monitoring() {
    // spec: link-supervision/baby-restarted-before-the-tap-failure
    let mut w = World::connected();
    // Ignored while connected, and on the baby side.
    w.input(PARENT, LinkInput::AcknowledgePeerStopped);
    w.input(BABY, LinkInput::AcknowledgePeerStopped);
    w.advance(3_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.state(BABY), LinkState::Connected);
    // The baby stopped, started again, and the tap arrives after the new session is up.
    w.stop(BABY);
    w.advance(3_000);
    w.start(BABY, 9);
    w.advance(60_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    w.input(PARENT, LinkInput::AcknowledgePeerStopped);
    w.advance(5_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
}

/// After 60 s the parent is at alarm level and has reported exactly one link loss since mark `m`
/// (it does not check for `PeerStopped`).
fn assert_escalation_continues(w: &mut World, m: usize) {
    // Level 2 comes at the latest 62 s after the last contact.
    let deadline = w
        .status(PARENT)
        .last_alive_ms
        .expect("last contact is known")
        + 62_000;
    if deadline > w.now {
        w.advance(deadline - w.now);
    }
    assert!(w.status(PARENT).level >= 2, "level 2 by last_alive + 62 s");
    w.advance(60_000);
    assert!(w.status(PARENT).level >= 2);
    assert_eq!(w.count_events(PARENT, m, is_link_lost), 1);
}

/// The baby drops out again; the relay replays `stored` as from `from`, which changes nothing.
/// Returns the event mark taken before the replay.
fn replay_while_the_baby_is_lost(w: &mut World, from: &str, stored: Value) -> usize {
    w.set_net(BABY, false);
    w.advance(27_000);
    assert_eq!(w.state(PARENT), LinkState::Reconnecting);
    let m = w.mark(PARENT);
    w.inject_signal(PARENT, from, stored);
    assert_eq!(w.state(PARENT), LinkState::Reconnecting);
    assert_escalation_continues(w, m);
    m
}

/// The pair is verified again 30 s after a restart.
fn settle_connected(w: &mut World) {
    w.advance(30_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
}

#[test]
fn a_stored_stop_after_a_parent_restart_is_ignored() {
    // spec: link-supervision/stored-stop-after-a-restart
    // spec: link-supervision/stop-for-another-session
    // The baby stopped on purpose once; a relay kept the notice. The parent has restarted since,
    // so the notice names a session that no longer exists.
    let mut w = pair_with_open_mailboxes();
    let stored = stop_envelope(&mut w, BABY);
    w.restart(PARENT, 4);
    w.restart(BABY, 3);
    settle_connected(&mut w);
    let m = replay_while_the_baby_is_lost(&mut w, "whoever", stored);
    assert_eq!(w.count_events(PARENT, m, is_peer_stopped), 0);
}

#[test]
fn a_stored_baby_stop_after_the_baby_restarted_is_ignored() {
    // spec: link-supervision/stored-stop-from-a-retired-sender-session
    // The stop is delivered once and honoured; the baby starts again with a new session and the
    // pair verifies. When the link is lost later, the relay replays the old notice to the
    // unchanged parent: it names a retired baby session.
    let mut w = pair_with_open_mailboxes();
    let stored = stop_envelope(&mut w, BABY);
    w.inject_signal(PARENT, "b", stored.clone());
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
    w.restart(BABY, 3);
    settle_connected(&mut w);
    replay_while_the_baby_is_lost(&mut w, "b", stored);
}

#[test]
fn a_stored_stop_is_ignored_when_the_baby_restarted_before_it_was_delivered() {
    // The notice was never delivered; the baby came back as a new session that the parent
    // confirmed, which retired the old one.
    let mut w = pair_with_open_mailboxes();
    let stored = stop_envelope(&mut w, BABY);
    w.restart(BABY, 3);
    settle_connected(&mut w);
    let handle = w.nodes[PARENT].link.live_attempt().unwrap();
    w.inject_signal(PARENT, "b", stored);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.nodes[PARENT].link.live_attempt(), Some(handle));
}

#[test]
fn a_replayed_stop_changes_nothing() {
    // spec: link-supervision/replayed-stop
    let mut w = parent_without_attempt();
    // New attempts cannot verify, so the baby's mailbox stays open for the stop.
    w.block_media = true;
    w.set_net(BABY, true);
    w.advance(20_000);
    let stop = stop_envelope(&mut w, BABY);
    w.block_media = false;
    w.inject_signal(PARENT, "b", stop.clone());
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
    let m = w.mark(PARENT);
    let before = w.status(PARENT);
    w.inject_signal(PARENT, "b", stop.clone());
    assert_eq!(w.status(PARENT), before);
    // A reopened mailbox does not make it count again (the replay state covers the whole run).
    w.server_restart();
    w.advance(5_000);
    w.inject_signal(PARENT, "b", stop);
    assert_eq!(w.count_events(PARENT, m, is_peer_stopped), 0);
}

#[test]
fn forged_stops_are_ignored_and_escalation_continues() {
    // spec: link-supervision/relay-forges-a-stop
    let mut w = parent_without_attempt();
    let good = {
        // A genuine stop of the baby's current session, kept back.
        w.block_media = true;
        w.set_net(BABY, true);
        w.advance(20_000);
        let stop = stop_envelope(&mut w, BABY);
        w.block_media = false;
        stop
    };
    w.set_net(BABY, false);
    let mut flipped = good.clone();
    let env = good["env"].as_str().unwrap();
    let mut chars: Vec<char> = env.chars().collect();
    let mid = chars.len() / 2;
    chars[mid] = if chars[mid] == 'A' { 'B' } else { 'A' };
    flipped["env"] = json!(chars.into_iter().collect::<String>());
    // A stop of the parent's own role, reflected back at the parent.
    let own_role = {
        let acts = w.nodes[PARENT].link.handle(w.now, LinkInput::Tick);
        let _ = acts;
        let mut other = SealedPeer::new(Role::Parent, &PSK_A, 77);
        other.say_to(
            MessageClass::Control,
            guardedsleep_core::envelope::SessionId::new([1; 16]),
            &json!({"type":"stop_notice"}),
        )
    };
    // Sealed under another pairing's key.
    let other_key = {
        let mut other = SealedPeer::new(Role::Baby, &PSK_B, 78);
        other.say_to(
            MessageClass::Control,
            guardedsleep_core::envelope::SessionId::new([1; 16]),
            &json!({"type":"stop_notice"}),
        )
    };
    // A PSK holder that never confirmed a session names the parent's session guess.
    let unconfirmed = {
        let mut other = SealedPeer::new(Role::Baby, &PSK_A, 79);
        other.say_to(
            MessageClass::Control,
            guardedsleep_core::envelope::SessionId::new([2; 16]),
            &json!({"type":"stop_notice"}),
        )
    };
    let forged = [
        json!({"type":"stop_notice"}),
        json!({"type":"stop_notice","aid":"5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a","mac":"0".repeat(64)}),
        flipped,
        own_role,
        other_key,
        unconfirmed,
    ];
    let m = w.mark(PARENT);
    for p in forged {
        w.inject_signal(PARENT, "anyone", p);
        assert_eq!(w.state(PARENT), LinkState::Reconnecting);
    }
    // Escalation is untouched and still reaches the alarm.
    assert_escalation_continues(&mut w, m);
    assert_eq!(w.count_events(PARENT, m, is_peer_stopped), 0);
    // The genuine one still works afterwards: nothing above was recorded as seen.
    w.inject_signal(PARENT, "b", good);
    assert_eq!(w.state(PARENT), LinkState::PeerStopped);
}

#[test]
fn a_stranger_stop_notice_never_counts() {
    let mut w = World::connected();
    w.inject_signal(PARENT, "stranger", json!({"type":"stop_notice"}));
    assert_eq!(w.state(PARENT), LinkState::Connected);
}
