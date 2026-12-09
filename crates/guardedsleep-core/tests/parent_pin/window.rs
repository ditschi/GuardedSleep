//! Tags both ways and the first-pairing window.

use crate::common::*;
use crate::support::{named_pair, pinned, pinned_cfg};
use guardedsleep_core::envelope::MessageClass;
use guardedsleep_core::link::{LinkInput, LinkState};
use guardedsleep_core::protocol::Role;
use guardedsleep_core::testing::SealedPeer;
use serde_json::json;

/// Gives the nodes an invite expiry (wall-clock Unix seconds) before their first start.
fn window(w: &mut World, nodes: &[usize], until: u64) {
    for &n in nodes {
        w.nodes[n].cfg.pin_window_until_s = Some(until);
        w.nodes[n].link = guardedsleep_core::link::Link::new(w.nodes[n].cfg.clone()).unwrap();
    }
}

/// A named pair whose invite window ends at 1_000_100 s.
fn windowed_pair() -> World {
    let mut w = named_pair("Pixel 8");
    window(&mut w, &[BABY, PARENT], 1_000_100);
    w
}

/// Starts both devices and tells each its wall clock.
fn start_with_clocks(w: &mut World, baby_s: u64, parent_s: u64) {
    w.start(BABY, 1);
    w.input(BABY, LinkInput::WallClock { unix_s: baby_s });
    w.start(PARENT, 2);
    w.input(PARENT, LinkInput::WallClock { unix_s: parent_s });
}

// spec: pairing/psk-holder-poses-as-the-baby-during-an-outage
#[test]
fn a_psk_holder_cannot_confirm_a_session_or_stop_a_pinned_parent() {
    // spec: link-supervision/psk-holder-after-pinning
    let mut w = named_pair("Pixel 8");
    w.connect_pair();
    // The baby goes dark; someone with the PSK takes its place in the room.
    w.set_net(BABY, false);
    w.advance(40_000); // the link is lost and the parent reopens its mailbox
    let pm = w.mark(PARENT);
    let attempts = w.nodes[PARENT].created.len();
    let i = w.add_impostor("evil", Role::Baby, &PSK_A, 0x71);
    w.impostor_greets(i, PARENT);
    let id = w.impostors[i].id.clone();
    let stop = w.impostors[i]
        .peer
        .say_unconfirmed(MessageClass::Control, &json!({"type":"stop_notice"}))
        .expect("the parent's session is a candidate");
    w.inject_signal(PARENT, &id, stop);
    w.advance(30_000);
    assert_ne!(w.state(PARENT), LinkState::PeerStopped);
    assert_eq!(
        w.count_events(PARENT, pm, security_warning("wrong_key_attempt")),
        1,
        "warned once (rate limited), no reply"
    );
    // The refused `here` was not answered: the attacker never got a confirmed session.
    assert!(w.impostors[i].peer.sess.peer_session().is_none());
    assert_eq!(
        w.nodes[PARENT].created.len(),
        attempts,
        "the impostor's frames start no attempt"
    );
    // The attacker leaves, the real baby comes back and connects.
    w.remove_impostor(i);
    w.set_net(BABY, true);
    w.advance(120_000);
    w.assert_both_connected();
}

// spec: pairing/secret-never-reached-the-baby
#[test]
fn after_the_window_the_raw_secret_is_never_sent_again_and_both_say_pair_again() {
    let mut w = windowed_pair();
    w.nodes[BABY].drop_pin_ack = true;
    start_with_clocks(&mut w, 1_000_000, 1_000_000);
    w.advance(5_000);
    // No acknowledgement, so no connection at the parent (a first pin connects only after the ack).
    assert_ne!(w.state(PARENT), LinkState::Connected);
    assert!(w.order.iter().any(|x| x == "pin:1"));
    // The baby forgets what it pinned (it never received it, as far as this test is concerned):
    // an unpinned baby after the window, a parent whose secret was never acknowledged.
    w.nodes[BABY].cfg.pinned_parent = None;
    w.nodes[BABY].cfg.pin_window_until_s = Some(1_000_100);
    let sent = w.order.iter().filter(|x| *x == "pin:1").count();
    w.restart(BABY, 11);
    w.input(BABY, LinkInput::WallClock { unix_s: 1_000_200 });
    w.restart(PARENT, 12);
    w.input(PARENT, LinkInput::WallClock { unix_s: 1_000_200 });
    w.advance(300_000);
    assert_eq!(
        w.order.iter().filter(|x| *x == "pin:1").count(),
        sent,
        "the raw secret is not sent outside the window, also not after a refusal"
    );
    assert_ne!(w.state(BABY), LinkState::Connected);
    assert_ne!(w.state(PARENT), LinkState::Connected);
    assert_eq!(w.status(BABY).cause.as_deref(), Some("pair_again"));
    assert_eq!(w.status(PARENT).cause.as_deref(), Some("baby_unrecognised"));
}

#[test]
fn a_baby_refuses_a_parent_pin_outside_its_invite_window() {
    let mut w = windowed_pair();
    start_with_clocks(&mut w, 1_000_500, 1_000_000);
    w.advance(30_000);
    assert!(
        pinned(&w, BABY).is_empty(),
        "no pin after the invite expired"
    );
    assert_ne!(w.state(BABY), LinkState::Connected);
}

// spec: pairing/secret-never-reached-the-baby
#[test]
fn the_parent_asks_for_a_new_code_after_the_third_untagged_baby_envelope_and_not_the_second() {
    // A parent whose secret was never acknowledged and whose invite window is over; the baby
    // (here a PSK holder, since the real baby never pinned) answers without a pin tag.
    let mut w = World::empty();
    let mut parent = pinned_cfg(Role::Parent);
    parent.pin_window_until_s = Some(1_000_100);
    let p = w.add_node(parent);
    w.start(p, 2);
    w.input(p, LinkInput::WallClock { unix_s: 1_000_200 });
    w.advance(1_000);
    let mut baby = SealedPeer::new(Role::Baby, &PSK_A, 0x71);
    let mut untagged = |w: &mut World| {
        let here = baby.here();
        w.inject_signal(p, "baby", here);
        w.status(p).cause.as_deref() == Some("baby_unrecognised")
    };
    let flagged: Vec<bool> = (0..3).map(|_| untagged(&mut w)).collect();
    assert_eq!(flagged, vec![false, false, true]);
}
