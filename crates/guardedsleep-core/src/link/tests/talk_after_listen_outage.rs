//! The after-talk listen and a long outage (`talk-then-listen`, requirement "After-talk listening
//! does not acknowledge"): a listen the recovery drops ends like an expired one.

use super::common::*;
use crate::link::verified::Recovery;
use crate::link::*;

#[test]
// spec: talk-back/link-loss-during-the-after-talk-listen-failure
fn a_listen_dropped_by_a_long_outage_ends_the_after_talk_listen_like_an_expiry() {
    let mut l = parent();
    l.watch.listen_intent = true;
    l.arm_after_listen_for_test(60_000);
    let mut out = Vec::new();
    // The outage began at 5 s and lasted past the 60 s a listen survives.
    clocked(&mut l, at(70_000)).parent_trusted(
        &Recovery {
            first: false,
            outage_start: Some(5_000),
            down_ms: 65_000,
        },
        &mut out,
    );
    let seen = events(out);
    assert!(seen.contains(&LinkEvent::ListenChanged { enabled: false }));
    assert!(
        seen.contains(&LinkEvent::AfterTalkListenEnded),
        "the end is announced like an expiry: {seen:?}"
    );
    assert!(
        !l.talk.after_listen_running(),
        "the window is closed, so no cover is left"
    );
}
