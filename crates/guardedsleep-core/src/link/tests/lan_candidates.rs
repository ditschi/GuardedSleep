//! LAN candidates reported by the platform's service discovery: while no mailbox works the core
//! tries admission against each one, at most 4 times a minute, and keeps the one that admits us
//! (`offline-lan`, "Recovery after a LAN address change").

use super::common::*;
use crate::link::*;
use crate::mailbox::{MailboxKind, MailboxState};
use crate::protocol::Role;
use serde_json::json;

const URL: &str = "ws://192.168.1.30:8787";

fn candidate(l: &mut Link, now: u64, host: &str, port: u16) -> Vec<LinkAction> {
    l.handle(
        now,
        LinkInput::LanCandidate {
            host: host.into(),
            port,
        },
    )
}

fn open_id(actions: &[LinkAction], url: &str) -> Option<u32> {
    actions.iter().find_map(|a| match a {
        LinkAction::OpenMailbox { id, url: u, kind } if u == url => {
            assert_eq!(*kind, MailboxKind::Lan);
            Some(*id)
        }
        _ => None,
    })
}

#[test]
fn an_offline_parent_tries_a_reported_candidate_and_stores_nothing_on_a_welcome() {
    let (mut l, _) = started(Role::Parent);
    let a = candidate(&mut l, 1_000, "192.168.1.30", 8787);
    let id = open_id(&a, URL).expect("the candidate is opened");

    l.handle(1_100, LinkInput::MailboxOpened { id });
    frame(
        &mut l,
        at(1_200),
        id,
        json!({"type":"challenge","nonce":"AAAAAAAAAAAAAAAAAAAAAA"}),
    );
    let before = l.handle(1_250, LinkInput::Tick);
    assert!(before.is_empty(), "nothing is persisted before the welcome");
    frame(
        &mut l,
        at(1_300),
        id,
        json!({"type":"welcome","clientId":"x"}),
    );
    assert_eq!(l.mb.relays[id as usize].state, MailboxState::Joined);

    // The relay's welcome proves nothing about the relay; `lan_confirm.rs` covers the sealed
    // message of the peer that stores the address.
    assert!(!l.cfg.mailboxes.iter().any(|m| m.url == URL));
    // The same candidate again is the same mailbox.
    let again = candidate(&mut l, 2_000, "192.168.1.30", 8787);
    assert!(open_id(&again, URL).is_none());
    assert_eq!(l.mb.relays.iter().filter(|m| m.url == URL).count(), 1);
}

#[test]
fn only_private_literals_are_accepted() {
    let (mut l, _) = started(Role::Parent);
    for (host, port) in [
        ("8.8.8.8", 8787),
        ("example.com", 8787),
        ("169.254.1.1", 8787),
        ("fe80::1", 8787),
        ("2001:db8::1", 8787),
        ("192.168.1.30", 0),
        ("127.0.0.1", 8787),
    ] {
        let a = candidate(&mut l, 1_000, host, port);
        assert!(opened(&a).is_empty(), "{host}:{port}");
    }
    assert_eq!(l.mb.relays.len(), 1, "no mailbox was added");
}

#[test]
fn a_unique_local_ipv6_candidate_is_accepted() {
    let (mut l, _) = started(Role::Parent);
    let a = candidate(&mut l, 1_000, "fd00::7", 8787);
    assert!(open_id(&a, "ws://[fd00::7]:8787").is_some());
}

#[test]
fn a_candidate_waits_while_a_mailbox_works_and_is_tried_once_none_does() {
    let (mut l, _) = started(Role::Parent);
    join_all(&mut l, at(500), &[0]);
    let a = candidate(&mut l, 1_000, "192.168.1.30", 8787);
    assert!(open_id(&a, URL).is_none(), "a mailbox still works");

    let b = l.handle(
        2_000,
        LinkInput::MailboxClosed {
            id: 0,
            reason: "gone".into(),
        },
    );
    assert!(
        open_id(&b, URL).is_some(),
        "now offline: the candidate opens"
    );
}

#[test]
fn at_most_four_tries_a_minute() {
    let (mut l, _) = started(Role::Parent);
    let mut tries = 0u32;
    // The refusal comes back at once; its own pump may open the candidate again.
    let refuse = |l: &mut Link, mut a: Vec<LinkAction>, tries: &mut u32| {
        while let Some(id) = open_id(&a, URL) {
            *tries += 1;
            a = l.handle(
                0,
                LinkInput::MailboxClosed {
                    id,
                    reason: "refused".into(),
                },
            );
        }
    };
    let first = candidate(&mut l, 1_000, "192.168.1.30", 8787);
    refuse(&mut l, first, &mut tries);
    for t in (1_500..=60_500).step_by(500) {
        let a = l.handle(t, LinkInput::Tick);
        refuse(&mut l, a, &mut tries);
    }
    assert_eq!(tries, 4, "the budget holds inside one minute");
    for t in (61_000..=90_000).step_by(500) {
        let a = l.handle(t, LinkInput::Tick);
        refuse(&mut l, a, &mut tries);
    }
    assert!(tries >= 5, "the budget refills: {tries}");
}

#[test]
fn a_baby_ignores_candidates() {
    let (mut l, _) = started(Role::Baby);
    let a = candidate(&mut l, 1_000, "192.168.1.30", 8787);
    assert!(opened(&a).is_empty());
    assert_eq!(l.mb.relays.len(), 1);
}
