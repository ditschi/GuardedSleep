//! Relay mailboxes: one mailbox per entry, failures stay local, junk changes nothing.

use super::common::*;
use crate::link::*;
use crate::mailbox::MailboxKind;
use crate::mailbox::MailboxState;
use crate::protocol::Role;
use serde_json::json;

#[test]
fn wrong_room_in_welcome_is_ignored() {
    let (mut l, _) = started(Role::Baby);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    frame(
        &mut l,
        at(2),
        0,
        json!({"type":"welcome","clientId":"x","roomId":"other"}),
    );
    assert_eq!(l.mb.relays[0].state, MailboxState::Open);
}

#[test]
fn every_relay_entry_is_its_own_mailbox_opened_at_its_own_address() {
    let (_, first) = two_relays(Role::Baby);
    let opens: Vec<_> = first
        .iter()
        .filter_map(|a| match a {
            LinkAction::OpenMailbox { id, url, .. } => Some((*id, url.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(opens, vec![(0, "wss://one.test"), (1, "wss://two.test")]);
}

#[test]
fn one_relay_failing_leaves_the_other_mailbox_alone() {
    let (mut l, _) = two_relays(Role::Baby);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    l.handle(1, LinkInput::MailboxOpened { id: 1 });
    welcome(&mut l, at(2), 1);
    assert_eq!(l.mb.relays[1].state, MailboxState::Joined);
    let out = l.handle(
        3,
        LinkInput::MailboxClosed {
            id: 0,
            reason: "x".into(),
        },
    );
    // The failed relay retries on its own backoff (none for the first failure); the joined
    // one is not touched.
    assert_eq!(l.mb.relays[0].state, MailboxState::Opening);
    assert_eq!(l.mb.relays[1].state, MailboxState::Joined);
    assert!(
        !out.iter()
            .any(|a| matches!(a, LinkAction::CloseMailbox { id: 1 }))
    );
}

#[test]
fn events_of_an_unknown_mailbox_are_ignored() {
    let (mut l, first) = started(Role::Baby);
    assert!(matches!(
        first.first(),
        Some(LinkAction::OpenMailbox { id: 0, kind: MailboxKind::Relay, url }) if url == "wss://relay.test"
    ));
    assert!(l.handle(1, LinkInput::MailboxOpened { id: 7 }).is_empty());
    assert_eq!(l.mb.relays[0].state, MailboxState::Opening);
    l.handle(2, LinkInput::MailboxOpened { id: 0 });
    l.handle(
        3,
        LinkInput::MailboxClosed {
            id: 7,
            reason: "x".into(),
        },
    );
    welcome(&mut l, at(4), 7);
    assert_eq!(
        l.mb.relays[0].state,
        MailboxState::Open,
        "only mailbox 0 exists"
    );
}

#[test]
fn malformed_server_input_never_changes_state() {
    let (mut l, _) = started(Role::Parent);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    for junk in ["", "{}", "[]", "null", "{\"type\":\"members\"}", "\u{0}"] {
        let a = l.handle(
            2,
            LinkInput::MailboxFrame {
                id: 0,
                bytes: junk.into(),
            },
        );
        assert!(
            a.iter()
                .all(|x| !matches!(x, LinkAction::CreateAttempt { .. }))
        );
    }
    assert_eq!(l.mb.relays[0].state, MailboxState::Open);
}

/// The room of mailbox 0 as the relay lists it: ourselves (`x`, from `welcome`) and one other.
fn room_with(l: &mut Link, now: u64, client: &str, role: &str) {
    let peers = json!([{"clientId":"x","role":"baby"}, {"clientId":client,"role":role}]);
    frame(l, at(now), 0, json!({"type":"members","peers":peers}));
}

#[test]
fn a_peer_role_member_makes_the_peer_present_on_that_mailbox() {
    let (mut l, _) = started(Role::Baby);
    assert!(
        !l.mb.relays[0].peer_present(),
        "a fresh mailbox knows no peer"
    );
    join_all(&mut l, at(1), &[0]);
    // Ourselves and another baby are no peer.
    room_with(&mut l, 2, "b2", "baby");
    assert!(!l.mb.relays[0].peer_present());
    room_with(&mut l, 3, "p1", "parent");
    assert!(l.mb.relays[0].peer_present());
}

#[test]
fn an_oversize_frame_is_dropped_and_does_not_keep_the_mailbox_alive() {
    let (mut l, _) = started(Role::Baby);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    let room = l.room_id().to_owned();
    let pad = "x".repeat(70 * 1024);
    frame(
        &mut l,
        at(2),
        0,
        json!({"type":"welcome","clientId":"x","roomId":room,"pad":pad}),
    );
    assert_eq!(l.mb.relays[0].state, MailboxState::Open, "dropped unparsed");
    let before = l.mb.relays[0].last_rx;
    l.handle(
        500,
        LinkInput::MailboxFrame {
            id: 0,
            bytes: "not json".into(),
        },
    );
    assert_eq!(l.mb.relays[0].last_rx, before, "junk is not a sign of life");
}

#[test]
fn a_members_frame_is_capped_and_a_peer_id_is_answered_once_per_window() {
    let (mut l, _) = started(Role::Baby);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    welcome(&mut l, at(2), 0);
    let peers = |from: usize, n: usize| -> Vec<_> {
        (from..from + n)
            .map(|i| json!({"clientId": format!("p{i}"), "role": "parent"}))
            .collect()
    };
    let envelopes = |l: &mut Link, now: u64, ps: Vec<serde_json::Value>| {
        let out = l.handle(
            now,
            LinkInput::MailboxFrame {
                id: 0,
                bytes: json!({"type":"members","peers":ps}).to_string(),
            },
        );
        out.iter()
            .filter(|a| matches!(a, LinkAction::MailboxSend { .. }))
            .count()
    };
    assert_eq!(envelopes(&mut l, 10, peers(0, 1500)), 16);
    assert_eq!(l.mb.relays[0].members.len(), 16);
    // The same ids flapping out and in within the window are not answered again.
    envelopes(&mut l, 20, vec![]);
    assert_eq!(envelopes(&mut l, 30, peers(0, 3)), 0);
    // After the window they are.
    envelopes(&mut l, 6_000, vec![]);
    assert_eq!(envelopes(&mut l, 6_100, peers(0, 3)), 3);
}
