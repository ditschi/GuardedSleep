//! Loss detection and the heartbeat: when a verified link counts as lost, to the millisecond.

use crate::common::*;
use crate::support::{close_times, last_message_from};
use guardedsleep_core::link::{LinkAction, LinkInput, LinkState};
use serde_json::{Value, json};

/// Both devices after the peer connection broke at `now`: when each first left `connected`, its
/// level then, and when it executed `close_attempt`.
struct Loss {
    at: [Option<u64>; 2],
    level: [u8; 2],
}

/// Steps 1 ms at a time until 15 010 ms after the later of the two last messages.
fn watch_for_loss(w: &mut World, last: [u64; 2]) -> Loss {
    let end = last[0].max(last[1]) + 15_010;
    let mut loss = Loss {
        at: [None, None],
        level: [0, 0],
    };
    while w.now < end {
        w.advance_by(1, 1);
        for n in [BABY, PARENT] {
            if loss.at[n].is_none() && w.state(n) != LinkState::Connected {
                loss.at[n] = Some(w.now);
                loss.level[n] = w.status(n).level;
            }
        }
    }
    loss
}

/// The last message each device received from its peer.
fn last_received(w: &World) -> [u64; 2] {
    [last_message_from(w, PARENT), last_message_from(w, BABY)]
}

#[test]
fn a_peer_silent_for_15_001_ms_is_lost_on_either_device() {
    // spec: link-supervision/peer-goes-silent
    for who in [BABY, PARENT] {
        let mut w = World::connected();
        w.advance(3_000);
        w.set_net(who, false);
        let last = last_received(&w);
        let loss = watch_for_loss(&mut w, last);
        for n in [BABY, PARENT] {
            assert_eq!(
                loss.at[n],
                Some(last[n] + 15_001),
                "node {n} (offline: {who}): alive at 15 000 ms, lost at 15 001 ms"
            );
            // Level 1 starts 20 s after the last message, five seconds after the 15 s liveness.
            assert_eq!(loss.level[n], 0, "node {n}: level 0 on the first loss");
            assert!(
                close_times(&w, n).contains(&(last[n] + 15_001)),
                "node {n}: close_attempt at 15 001 ms, got {:?}",
                close_times(&w, n)
            );
        }
    }
}

/// A verified pair, the parent's live attempt and the position in its attempt log.
fn verified_parent() -> (World, u32, usize) {
    let mut w = World::connected();
    w.advance(3_000);
    let handle = w.nodes[PARENT].link.live_attempt().expect("verified");
    let m = w.nodes[PARENT].attempt_log.len();
    (w, handle, m)
}

#[test]
fn disconnected_alone_is_not_loss_and_silence_after_it_is_lost_at_15_001_ms() {
    // spec: link-supervision/disconnected-alone-is-not-loss
    let (mut w, handle, m) = verified_parent();
    w.input(
        PARENT,
        LinkInput::AttemptPcState {
            attempt: handle,
            state: "disconnected".into(),
        },
    );
    w.advance(20_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.state(BABY), LinkState::Connected);
    assert!(
        w.nodes[PARENT].attempt_log[m..]
            .iter()
            .all(|(_, a)| !matches!(a, LinkAction::CloseAttempt { .. })),
        "no close_attempt while heartbeats keep arriving"
    );
    // Silence follows the report: the loss comes only at 15 001 ms after the last message.
    w.set_net(BABY, false);
    let last = last_received(&w);
    let loss = watch_for_loss(&mut w, last);
    assert_eq!(loss.at[PARENT], Some(last[PARENT] + 15_001));
}

#[test]
fn a_failed_or_closed_peer_connection_and_a_closed_data_channel_are_loss_at_once() {
    // spec: link-supervision/peer-connection-fails-or-datachannel-closes
    let inputs: [fn(u32) -> LinkInput; 3] = [
        |attempt| LinkInput::AttemptPcState {
            attempt,
            state: "failed".into(),
        },
        |attempt| LinkInput::AttemptPcState {
            attempt,
            state: "closed".into(),
        },
        |attempt| LinkInput::AttemptDataClosed { attempt },
    ];
    for (i, input) in inputs.into_iter().enumerate() {
        let (mut w, handle, m) = verified_parent();
        w.input(PARENT, input(handle));
        assert_eq!(w.state(PARENT), LinkState::Reconnecting, "input {i}");
        assert!(
            w.nodes[PARENT].attempt_log[m..]
                .iter()
                .any(|(t, a)| *t == w.now && matches!(a, LinkAction::CloseAttempt { .. })),
            "input {i}: close_attempt in the same input"
        );
    }
}

fn heartbeat_with_t(t: &Value, seq: u64) -> String {
    json!({"type":"heartbeat","v":3,"t":t,"seq":seq}).to_string()
}

/// The parent hears no heartbeat of the baby; `t` is what injected heartbeats carry every 5 s for
/// a minute (`None`: nothing is injected). Returns the world and the mark before the minute.
fn parent_hearing_only(t: Option<Value>) -> (World, usize) {
    let mut w = World::connected();
    w.advance(3_000);
    w.nodes[BABY].drop_heartbeats = true;
    let m = w.mark(PARENT);
    for i in 0..12 {
        if let Some(t) = &t {
            w.inject_data(PARENT, &heartbeat_with_t(t, 100 + i));
        }
        w.advance(5_000);
    }
    (w, m)
}

#[test]
fn the_heartbeat_t_is_opaque_and_keeps_the_peer_alive() {
    // spec: link-supervision/opaque-t
    let (control, _) = parent_hearing_only(None);
    assert!(
        !close_times(&control, PARENT).is_empty(),
        "control: without any heartbeat the parent loses the baby"
    );
    let mut cases = vec![json!("x"), json!(-1)];
    let (probe, _) = parent_hearing_only(None);
    cases.push(json!(probe.now + 3_600_000));
    for t in cases {
        let (w, m) = parent_hearing_only(Some(t.clone()));
        assert_eq!(w.state(PARENT), LinkState::Connected, "t = {t}");
        assert_eq!(w.count_events(PARENT, m, is_link_lost), 0, "t = {t}");
        assert!(
            close_times(&w, PARENT).is_empty(),
            "t = {t}: no close_attempt, got {:?}",
            close_times(&w, PARENT)
        );
        assert_eq!(
            // A baby with no capture buffers for 30 s states `mic_silent` (`fix-field-test-audio`);
            // that is a status, not a link change. A late heartbeat is rated (`quiet-link-no-rtp`):
            // that is a rating, not a link change either.
            w.count_events(PARENT, m, |e| !matches!(
                e,
                guardedsleep_core::link::LinkEvent::PeerHeartbeat { .. }
                    | guardedsleep_core::link::LinkEvent::PeerStatus { .. }
                    | guardedsleep_core::link::LinkEvent::QualityChanged { .. }
            )),
            0,
            "t = {t}: no state change and no hint: {:?}",
            w.events_since(PARENT, m)
        );
    }
}

#[test]
fn a_baby_detects_a_silent_parent_at_15_001_ms_while_the_baby_direction_stays_intact() {
    // spec: link-supervision/baby-learns-whether-a-parent-listens
    // sim: `wifi-parent-90s.json` asserts the baby's `link_lost` 60 000..62 000 ms after the last
    // contact in the simulation.
    let mut w = World::connected();
    w.advance(15_000);
    assert_eq!(w.now, 20_000);
    w.nodes[PARENT].drop_heartbeats = true;
    let t = last_message_from(&w, PARENT);
    let mut lost_at = None;
    while w.now < t + 15_010 {
        w.advance_by(1, 1);
        if lost_at.is_none() && w.state(BABY) != LinkState::Connected {
            lost_at = Some(w.now);
        }
    }
    assert_eq!(lost_at, Some(t + 15_001), "as the parent would");
    assert!(
        last_message_from(&w, BABY) > t,
        "the baby's direction stayed intact while the parent went silent"
    );
}

#[test]
fn a_server_restart_while_verified_leaves_both_links_alone_and_opens_no_mailbox() {
    // spec: link-supervision/signaling-server-restarts-while-connected
    let mut w = World::connected();
    w.advance(3_000);
    let handles = [BABY, PARENT].map(|n| w.nodes[n].link.live_attempt());
    let opened = [BABY, PARENT].map(|n| w.nodes[n].open_signaling_calls);
    let marks = [BABY, PARENT].map(|n| w.mark(n));
    w.server_restart();
    w.advance(60_000);
    for n in [BABY, PARENT] {
        assert_eq!(w.state(n), LinkState::Connected, "node {n}");
        assert_eq!(w.nodes[n].link.live_attempt(), handles[n], "node {n}");
        assert_eq!(w.nodes[n].open_signaling_calls, opened[n], "node {n}");
        assert_eq!(
            w.count_events(n, marks[n], |e| matches!(
                e,
                guardedsleep_core::link::LinkEvent::Status { .. }
            )),
            0,
            "node {n}"
        );
    }
}
