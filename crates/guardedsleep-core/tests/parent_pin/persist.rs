//! The secret is persisted before it is sent and repeated until acknowledged.

use crate::common::*;
use crate::support::{is_unknown_parent_warning, named_pair, names, pinned};
use guardedsleep_core::link::{LinkEvent, LinkState};

#[test]
fn the_secret_is_emitted_before_the_message_that_carries_it() {
    let mut w = named_pair("Pixel 8");
    w.connect_pair();
    let at = |m: &str| w.order.iter().position(|x| x == m);
    let (pinned, sent) = (at("pinned:1").unwrap(), at("pin:1").unwrap());
    assert!(pinned < sent, "{:?}", w.order);
    // Every send of the raw secret is preceded by its own persist event.
    let sends = w.order.iter().filter(|x| *x == "pin:1").count();
    let persists = w.order.iter().filter(|x| *x == "pinned:1").count();
    assert!(
        persists > sends,
        "one per send plus the acknowledgement: {:?}",
        w.order
    );
}

// spec: pairing/acknowledgement-lost-before-a-parent-restart
#[test]
fn a_lost_acknowledgement_and_a_parent_restart_reconnect_without_forgetting() {
    let mut w = named_pair("Pixel 8");
    w.nodes[BABY].drop_pin_ack = true;
    w.start_pair();
    // The parent shows no connection before the acknowledgement (design: a first pin connects
    // only after the pin ack).
    assert_ne!(w.state(PARENT), LinkState::Connected);
    // The baby pinned; the parent never heard it. The parent restarts with what it persisted.
    assert_eq!(pinned(&w, BABY).len(), 1);
    assert_eq!(
        w.nodes[PARENT].cfg.pinned_parent.as_ref(),
        Some(&pinned(&w, BABY)[0])
    );
    w.nodes[BABY].drop_pin_ack = false;
    let (bm, pm) = (w.mark(BABY), w.mark(PARENT));
    w.restart(PARENT, 12);
    w.advance(60_000);
    w.assert_both_connected();
    assert_eq!(w.count_events(BABY, bm, is_unknown_parent_warning), 0);
    assert_eq!(
        w.count_events(PARENT, pm, |e| matches!(
            e,
            LinkEvent::SecurityWarning { .. }
        )),
        0
    );
    assert_eq!(names(&w, BABY, bm), vec!["Pixel 8".to_owned()]);
}

#[test]
fn a_lost_acknowledgement_is_repeated_within_the_run() {
    let mut w = named_pair("Pixel 8");
    w.nodes[BABY].drop_pin_ack = true;
    w.start_pair();
    // Without the acknowledgement the parent shows no connection (a first pin connects only
    // after the pin ack).
    assert_ne!(w.state(PARENT), LinkState::Connected);
    // The link drops and recovers in the same run: the parent still repeats the secret.
    w.outage(BABY, 40_000, 40_000);
    // The repeated secret reaches the baby, whose baby proof (the acknowledgement is lost) lets
    // the parent trust the new attempt.
    w.assert_both_connected();
    assert_eq!(pinned(&w, PARENT).len(), 1, "one secret for the whole run");
}

#[test]
fn the_secret_is_emitted_again_with_every_repeat_while_unacknowledged() {
    let mut w = named_pair("Pixel 8");
    w.nodes[BABY].drop_pin_ack = true;
    w.start_pair();
    w.outage(BABY, 40_000, 40_000);
    let sends = w.order.iter().filter(|x| *x == "pin:1").count();
    let persists = w.order.iter().filter(|x| *x == "pinned:1").count();
    assert!(sends >= 2, "{:?}", w.order);
    assert_eq!(persists, sends, "one persist event per send: {:?}", w.order);
}
