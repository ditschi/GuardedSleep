//! The closed mailboxes and the calm reachability hint.

use crate::common::*;
use guardedsleep_core::link::LinkState;

#[test]
fn a_reachability_check_pings_a_socket_that_never_says_hello() {
    let mut w = World::connected();
    let start = w.frames.len();
    let opens = w.nodes[BABY].open_signaling_calls;
    w.advance(30 * 60 * 1000 + 5_000);
    // Both devices opened one socket for the check and said nothing but a ping on it: no hello
    // (so no room id), no signal (so no sealed envelope and no tag), no key.
    assert_eq!(w.nodes[BABY].open_signaling_calls, opens + 1);
    let frames: Vec<&str> = w.frames[start..].iter().map(|(_, f)| f.as_str()).collect();
    assert_eq!(frames.len(), 2, "{frames:?}");
    assert!(
        frames.iter().all(|f| *f == r#"{"type":"ping"}"#),
        "{frames:?}"
    );
    for n in [BABY, PARENT] {
        let room = w.nodes[n].link.room_id().to_owned();
        assert!(frames.iter().all(|f| !f.contains(&room)));
        assert_eq!(w.state(n), LinkState::Connected);
        assert!(w.client_id(n).is_none(), "the socket is closed again");
        assert_eq!(
            w.count_events(n, 0, is_hint),
            0,
            "a reachable server raises no hint"
        );
    }
}

/// A connected pair whose parent is offline while its first reachability check runs.
fn parent_offline_during_its_check() -> World {
    let mut w = World::connected();
    w.advance(30 * 60 * 1000 - 8_000);
    w.nodes[PARENT].net_up = false;
    w.advance(14_000);
    w.nodes[PARENT].net_up = true;
    w
}

#[test]
fn an_unreachable_check_raises_the_calm_hint_and_the_next_one_clears_it() {
    // The parent is offline during its check only.
    let mut w = parent_offline_during_its_check();
    w.advance(1_000);
    assert_eq!(
        w.count_events(PARENT, 0, hint("recovery_path_unavailable", true)),
        1
    );
    assert_eq!(
        w.count_events(BABY, 0, hint("recovery_path_unavailable", true)),
        0
    );
    assert_eq!(
        w.state(PARENT),
        LinkState::Connected,
        "a hint is not an alarm"
    );
    assert_eq!(w.status(PARENT).level, 0);
    // The next check finds the server again.
    w.advance(30 * 60 * 1000);
    assert_eq!(
        w.count_events(PARENT, 0, hint("recovery_path_unavailable", false)),
        1
    );
}

#[test]
fn losing_the_attempt_clears_the_hint_and_reopens_the_mailbox_at_once() {
    let mut w = parent_offline_during_its_check();
    assert_eq!(
        w.count_events(PARENT, 0, hint("recovery_path_unavailable", true)),
        1
    );
    let opens = w.nodes[PARENT].open_signaling_calls;
    w.set_net(BABY, false);
    w.advance(30_000);
    assert_eq!(
        w.count_events(PARENT, 0, hint("recovery_path_unavailable", false)),
        1
    );
    assert!(w.nodes[PARENT].open_signaling_calls > opens);
}
