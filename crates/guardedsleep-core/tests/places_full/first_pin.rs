//! A parent that is pinning for the first time: `places_full` counts as the acknowledgement.

use crate::common::*;
use crate::support::*;
use guardedsleep_core::link::LinkState;

// spec: connection-status/never-looks-monitored-failure
// spec: link-supervision/new-parent-paired-a-minute-ago-failure
#[test]
fn an_unacknowledged_first_pin_shows_no_connected_and_persists_nothing() {
    let (mut w, secret) = unacknowledged_first_pin();
    w.advance(5_000);
    assert_eq!(secret.len(), 32, "the secret was handed over");
    assert_ne!(w.state(PARENT), LinkState::Connected, "not before PinAck");
    assert_eq!(w.count_events(PARENT, 0, is_connected), 0);
    assert_eq!(persisted(&w, PARENT), 0, "no connected_since_start yet");
    assert!(!w.nodes[PARENT].cfg.connected_since_start);
}

// spec: link-supervision/new-parent-paired-a-minute-ago-failure
#[test]
fn places_full_while_unacknowledged_acts_as_the_pin_ack() {
    let (mut w, secret) = refused_first_pin();
    assert_eq!(secret.len(), 32, "the parent generated a secret");
    assert_eq!(places_full_events(&w, PARENT), 1);
    assert_eq!(cleared(&w, PARENT), 1);
    assert_eq!(persisted(&w, PARENT), 0, "never connected");
    assert_eq!(w.count_events(PARENT, 0, is_connected), 0);
    // The pin is kept: the acknowledgement ends the repeats and the secret never goes out again.
    let sends = w.sent_of(PARENT, "parent_pin").len();
    w.advance(120_000);
    assert_eq!(w.sent_of(PARENT, "parent_pin").len(), sends);
    let kept = w.nodes[PARENT].cfg.pinned_parent.as_ref().map(|s| &s.bytes);
    assert_eq!(kept, Some(&secret));
    assert_eq!(w.status(PARENT).level, 0);
}

// spec: link-supervision/new-parent-paired-a-minute-ago-failure
// spec: connection-status/grandma-missed-the-start
#[test]
fn after_a_restart_the_parent_proves_instead_of_sending_the_secret_and_connects_later() {
    let (mut w, _) = refused_first_pin();
    let sends = w.sent_of(PARENT, "parent_pin").len();
    // A later window: the baby kept the pin (and now answers), the parent restarts.
    w.nodes[BABY].drop_pin_ack = false;
    w.restart(BABY, 11);
    w.restart(PARENT, 12);
    w.advance(60_000);
    w.assert_both_connected();
    assert_eq!(
        w.sent_of(PARENT, "parent_pin").len(),
        sends,
        "no raw secret again"
    );
}
