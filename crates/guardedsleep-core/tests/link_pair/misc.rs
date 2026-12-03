//! Room ids, attempt ids and callbacks for attempts the link no longer knows.

use crate::common::*;
use crate::support::hb;
use guardedsleep_core::link::{LinkAction, LinkInput};

#[test]
fn rooms_are_derived_from_the_psk() {
    let w = World::pair(&PSK_A, &PSK_B);
    assert_ne!(w.nodes[BABY].link.room_id(), w.nodes[PARENT].link.room_id());
    assert_eq!(w.nodes[BABY].link.room_id().len(), 22);
}

#[test]
fn entropy_makes_attempt_ids_deterministic() {
    let run = |entropy: u64| {
        let mut w = World::pair(&PSK_A, &PSK_A);
        w.start(BABY, entropy);
        w.start(PARENT, 2);
        w.advance(3_000);
        // The ids travel inside sealed envelopes; read them from the decrypted messages.
        w.nodes
            .iter()
            .flat_map(|n| n.sent.iter())
            .filter_map(|(m, _)| m["aid"].as_str().map(str::to_owned))
            .collect::<Vec<_>>()
    };
    assert_eq!(run(5), run(5));
    assert_ne!(run(5), run(6));
    for aid in run(5) {
        assert_eq!(aid.len(), 32);
        assert!(aid.bytes().all(|b| b.is_ascii_hexdigit()));
    }
}

#[test]
fn a_started_link_ignores_a_second_start_and_inputs_for_unknown_handles() {
    let mut w = World::connected();
    let handle = w.nodes[BABY].link.live_attempt().unwrap();
    let a = w.nodes[BABY]
        .link
        .handle(w.now, LinkInput::Start { entropy: 1 });
    assert!(a.is_empty());
    for bogus in [handle + 7, 0] {
        let a = w.nodes[BABY].link.handle(
            w.now,
            LinkInput::AttemptDataMessage {
                attempt: bogus,
                text: hb(1),
            },
        );
        assert!(a.is_empty(), "{a:?}");
    }
    assert_eq!(w.nodes[BABY].link.live_attempt(), Some(handle));
}

#[test]
fn late_callbacks_for_a_closed_attempt_are_dropped() {
    // spec: link-supervision/late-callback-from-a-closed-attempt
    let mut w = World::connected();
    w.set_net(BABY, false);
    w.advance(60_000);
    let old = w.nodes[BABY].created[0];
    let state = w.status(BABY).state;
    let acts = w.nodes[BABY].link.handle(
        w.now,
        LinkInput::AttemptDataMessage {
            attempt: old,
            text: hb(9),
        },
    );
    assert!(
        !acts
            .iter()
            .any(|a| matches!(a, LinkAction::SendData { attempt, .. } if *attempt == old))
    );
    assert!(acts.iter().all(|a| !matches!(a, LinkAction::Emit { .. })));
    let acts = w.nodes[BABY].link.handle(
        w.now,
        LinkInput::AttemptPcState {
            attempt: old,
            state: "connected".into(),
        },
    );
    assert!(acts.iter().all(|a| !matches!(a, LinkAction::Emit { .. })));
    assert_eq!(w.status(BABY).state, state, "the state is unchanged");
}

#[test]
fn a_late_data_open_for_a_closed_attempt_keeps_the_pending_resend() {
    // Media never opens, so the offer/answer (or request_offer) stays unanswered and armed.
    let mut w = World::blocked_media();
    w.advance(3_000);
    let live: Vec<(usize, u32)> = [BABY, PARENT]
        .into_iter()
        .filter_map(|n| w.nodes[n].link.live_attempt().map(|h| (n, h)))
        .collect();
    assert!(!live.is_empty());
    for (n, h) in live {
        // A handle the link no longer knows: a callback that raced the close.
        w.input(n, LinkInput::AttemptDataOpen { attempt: h + 1000 });
    }
    w.advance(8_000);
    let mut seen = std::collections::HashSet::new();
    let resent = w
        .server_signal_log
        .iter()
        .any(|(from, p)| !seen.insert((from.clone(), p.to_string())));
    assert!(
        resent,
        "the unanswered message must still be sent once more"
    );
}
