//! Pinning the parent secret on the first verification and refusing unknown parents.

use crate::common::*;
use crate::support::{hex, is_unknown_parent_warning, named_pair, names, pinned};
use guardedsleep_core::link::LinkState;
use guardedsleep_core::pairing::ParentSecret;
use guardedsleep_core::protocol::Role;
use guardedsleep_core::testing::SealedPeer;

#[test]
fn the_first_verification_pins_the_secret_and_shows_the_name() {
    let mut w = named_pair("Pixel 8");
    w.connect_pair();
    let baby = pinned(&w, BABY);
    let parent = pinned(&w, PARENT);
    assert_eq!(baby.len(), 1);
    assert_eq!(
        parent.len(),
        1,
        "the parent keeps it after the acknowledgement"
    );
    assert_eq!(baby[0], parent[0]);
    assert_eq!(baby[0].bytes.len(), 32);
    assert_eq!(names(&w, BABY, 0), vec!["Pixel 8".to_owned()]);
    // Persisted like the platforms do; a pinned config is the next run's input.
    assert_eq!(w.nodes[BABY].cfg.pinned_parent.as_ref(), Some(&baby[0]));
    assert_eq!(w.nodes[PARENT].cfg.pinned_parent.as_ref(), Some(&parent[0]));
}

#[test]
fn the_secret_never_goes_through_a_mailbox_or_a_log_line() {
    let mut w = named_pair("Pixel 8");
    w.connect_pair();
    w.advance(60_000);
    let secret = hex(&pinned(&w, BABY)[0].bytes);
    for (_, frame) in &w.frames {
        assert!(
            !frame.contains(&secret),
            "a mailbox frame carries the secret"
        );
    }
    for n in [BABY, PARENT] {
        for (message, _) in &w.nodes[n].sent {
            assert!(!message.to_string().contains(&secret), "a sealed message");
        }
        // `Debug` of events, config and actions is redacted (the one carrier is `ParentPinned`).
        assert!(!format!("{:?}", w.nodes[n].events).contains(&secret));
        assert!(!format!("{:?}", w.nodes[n].cfg).contains(&secret));
    }
    // The envelope tag is a MAC of the nonce: it never reveals the secret either.
    for (_, payload) in &w.server_signal_log {
        assert!(!payload.to_string().contains(&secret));
    }
}

#[test]
fn later_attempts_prove_the_secret_and_the_baby_shows_the_name_again() {
    let mut w = named_pair("Pixel 8");
    w.connect_pair();
    let m = w.mark(BABY);
    w.restart(BABY, 11);
    w.restart(PARENT, 12);
    w.advance(60_000);
    w.assert_both_connected();
    assert_eq!(names(&w, BABY, m), vec!["Pixel 8".to_owned()]);
    assert_eq!(w.count_events(BABY, m, is_security_warning), 0);
    // Pinning happened once: the later runs only prove.
    assert_eq!(pinned(&w, BABY).len(), 1);
    assert_eq!(pinned(&w, PARENT).len(), 1);
}

#[test]
fn a_parent_that_lost_the_secret_is_refused_before_any_attempt_and_warned_about() {
    let mut w = named_pair("Pixel 8");
    w.connect_pair();
    w.nodes[PARENT].cfg.pinned_parent = None;
    let baby_attempts = w.nodes[BABY].created.len();
    let m = w.mark(BABY);
    w.restart(PARENT, 12);
    w.advance(120_000);
    assert_eq!(
        w.nodes[BABY].created.len(),
        baby_attempts,
        "the baby never offers to a parent it did not pin"
    );
    assert_eq!(w.count_events(BABY, m, is_unknown_parent_warning), 1);
    assert_ne!(w.state(PARENT), LinkState::Connected);
    assert!(names(&w, BABY, m).is_empty());
    // A warning is not a reply: the refused parent learns nothing from the baby.
    assert!(
        w.nodes[BABY]
            .sent_signal_types
            .iter()
            .all(|t| t != "request_offer")
    );
}

#[test]
fn warnings_about_unknown_parents_are_rate_limited() {
    let mut w = named_pair("Pixel 8");
    w.connect_pair();
    w.nodes[PARENT].cfg.pinned_parent = None;
    let m = w.mark(BABY);
    w.restart(PARENT, 12);
    w.advance(250_000);
    assert_eq!(w.count_events(BABY, m, is_unknown_parent_warning), 1);
    w.advance(200_000);
    assert!(w.count_events(BABY, m, is_unknown_parent_warning) >= 2);
}

/// Delivers an envelope without a pin tag from a PSK holder of the other role to node `n` at each
/// offset (ms after the first one) and tells for each whether it raised the security warning that
/// role gets: `unknown_parent_attempt` on a baby, `wrong_key_attempt` on a parent.
fn refusals_at(w: &mut World, n: usize, offsets: &[u64]) -> Vec<bool> {
    let (from, key) = match w.nodes[n].cfg.role {
        Role::Baby => (Role::Parent, "unknown_parent_attempt"),
        Role::Parent => (Role::Baby, "wrong_key_attempt"),
    };
    let mut holder = SealedPeer::new(from, &PSK_A, 0x71);
    let t0 = w.now;
    offsets
        .iter()
        .map(|offset| {
            if t0 + offset > w.now {
                w.advance(t0 + offset - w.now);
            }
            let m = w.mark(n);
            let here = holder.here();
            w.inject_signal(n, "evil", here);
            w.count_events(n, m, security_warning(key)) > 0
        })
        .collect()
}

/// A lone device that holds a pinned parent secret and has been running for a second.
fn pinned_alone(role: Role) -> (World, usize) {
    let mut w = World::empty();
    let mut c = cfg(role, &PSK_A);
    c.pinned_parent = Some(ParentSecret {
        bytes: vec![0x33; 32],
    });
    let n = w.add_node(c);
    w.start(n, 1);
    w.advance(1_000);
    (w, n)
}

// spec: pairing/warnings-are-rate-limited
#[test]
fn a_pinned_baby_warns_about_an_unknown_parent_once_per_300_000_ms() {
    let (mut w, baby) = pinned_alone(Role::Baby);
    let warned = refusals_at(&mut w, baby, &[0, 100_000, 299_999, 300_000]);
    assert_eq!(warned, vec![true, false, false, true]);
    assert!(
        w.nodes[baby].created.is_empty(),
        "no attempt for a refused parent"
    );
}

// spec: pairing/warnings-are-rate-limited
#[test]
fn a_pinned_parent_warns_about_a_foreign_baby_once_per_300_000_ms() {
    // The window is over for a parent whose secret is acknowledged: the baby's tag is required.
    let (mut w, parent) = pinned_alone(Role::Parent);
    let warned = refusals_at(&mut w, parent, &[0, 100_000, 299_999, 300_000]);
    assert_eq!(warned, vec![true, false, false, true]);
}
