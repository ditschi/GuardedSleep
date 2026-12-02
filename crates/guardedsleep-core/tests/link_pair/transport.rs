//! The relay mailbox socket: ping cadence and the dead-socket timeout, to the millisecond.

use crate::support::joined_link;
use guardedsleep_core::link::{LinkAction, LinkInput};
use guardedsleep_core::protocol::Role;

#[test]
fn a_quiet_open_mailbox_sends_exactly_one_ping_every_15_000_ms() {
    // spec: link-supervision/ping-cadence
    let (mut link, _) = joined_link(Role::Baby, "b");
    let mut pings = Vec::new();
    for now in 4..=100_000u64 {
        if now % 1_000 == 0 {
            // The server answers every ping: the socket stays alive.
            link.handle(
                now,
                LinkInput::MailboxFrame {
                    id: 0,
                    bytes: r#"{"type":"pong"}"#.to_owned(),
                },
            );
        }
        for a in link.handle(now, LinkInput::Tick) {
            if matches!(&a, LinkAction::MailboxSend { frame, .. } if frame.contains("\"ping\"")) {
                pings.push(now);
            }
        }
    }
    assert!(pings.len() >= 6, "{pings:?}");
    let gaps: Vec<u64> = pings.windows(2).map(|p| p[1] - p[0]).collect();
    assert!(gaps.iter().all(|g| *g == 15_000), "{pings:?}");
}

#[test]
fn a_socket_that_stops_delivering_is_open_at_34_999_ms_and_closed_and_reopened_at_35_000_ms() {
    // spec: link-supervision/half-open-relay-socket-in-a-browser
    let (mut link, _) = joined_link(Role::Baby, "b");
    let last_rx = 3;
    for now in (500..last_rx + 34_999).step_by(500) {
        let acts = link.handle(now, LinkInput::Tick);
        assert!(
            !acts.contains(&LinkAction::CloseMailbox { id: 0 }),
            "at {now}"
        );
    }
    let acts = link.handle(last_rx + 34_999, LinkInput::Tick);
    assert!(
        !acts.contains(&LinkAction::CloseMailbox { id: 0 }),
        "34 999 ms"
    );
    let mut acts = link.handle(last_rx + 35_000, LinkInput::Tick);
    assert!(
        acts.contains(&LinkAction::CloseMailbox { id: 0 }),
        "35 000 ms: {acts:?}"
    );
    for now in last_rx + 35_001..last_rx + 40_000 {
        acts.extend(link.handle(now, LinkInput::Tick));
    }
    assert!(
        acts.iter()
            .any(|a| matches!(a, LinkAction::OpenMailbox { .. })),
        "it is opened again: {acts:?}"
    );
}
