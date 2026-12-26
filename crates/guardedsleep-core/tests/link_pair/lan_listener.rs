//! The baby's own LAN listener address travels to the parent as the `l:` entry of the mailbox
//! update over the verified DataChannel (`offline-lan`, "Recovery after a LAN address change").

use crate::common::*;
use guardedsleep_core::invite::InviteMailbox;
use guardedsleep_core::link::{LinkEvent, LinkInput};
use guardedsleep_core::mailbox::MailboxKind;

fn listener(host: &str, port: u16) -> LinkInput {
    LinkInput::LanListener {
        host: host.into(),
        port,
        join: false,
    }
}

/// The mailbox sets the parent stored, oldest first.
fn stored(w: &World) -> Vec<Vec<InviteMailbox>> {
    w.nodes[PARENT]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::MailboxesUpdated { mailboxes } => Some(mailboxes.clone()),
            _ => None,
        })
        .collect()
}

fn lan_urls(set: &[InviteMailbox]) -> Vec<&str> {
    set.iter()
        .filter(|m| m.kind == MailboxKind::Lan)
        .map(|m| m.url.as_str())
        .collect()
}

#[test]
fn an_address_known_before_verification_reaches_the_parent_after_it() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    w.input(BABY, listener("192.168.1.20", 8787));
    w.start(PARENT, 2);
    w.advance(5_000);
    let sets = stored(&w);
    assert_eq!(sets.len(), 1, "{sets:?}");
    assert_eq!(lan_urls(&sets[0]), ["ws://192.168.1.20:8787"]);
    assert!(
        sets[0].iter().any(|m| m.kind == MailboxKind::Relay),
        "the relay entries stay in the set: {:?}",
        sets[0]
    );
}

/// A verified pair whose baby listens at 192.168.1.20:8787.
fn verified_pair() -> World {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    w.input(BABY, listener("192.168.1.20", 8787));
    w.connect_pair();
    w
}

#[test]
fn a_new_address_while_verified_replaces_the_old_one_at_the_parent() {
    let mut w = verified_pair();
    w.input(BABY, listener("192.168.1.77", 8788));
    w.advance(1_000);
    let sets = stored(&w);
    assert_eq!(sets.len(), 2, "{sets:?}");
    assert_eq!(lan_urls(&sets[1]), ["ws://192.168.1.77:8788"]);
    let updates = w.nodes[BABY]
        .data_sent
        .iter()
        .filter(|(_, m)| m["type"] == "mailboxes")
        .count();
    assert_eq!(updates, 2, "one per verification, one per change");
}

#[test]
fn a_stopped_listener_leaves_the_parent_with_its_last_known_address() {
    let mut w = verified_pair();
    w.input(BABY, LinkInput::LanListenerStopped);
    w.advance(1_000);
    assert_eq!(stored(&w).len(), 1, "stopping sends nothing");
}

#[test]
fn only_a_private_address_is_sent_and_a_parent_ignores_the_input() {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    w.input(BABY, listener("8.8.8.8", 8787));
    w.input(BABY, listener("example.com", 8787));
    w.input(PARENT, listener("192.168.1.20", 8787));
    w.start(PARENT, 2);
    w.advance(5_000);
    for set in stored(&w) {
        assert!(lan_urls(&set).is_empty(), "{set:?}");
    }
}
