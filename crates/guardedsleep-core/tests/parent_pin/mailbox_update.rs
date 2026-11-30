//! The mailbox set the baby sends to the parent.

use crate::common::*;
use crate::support::pinned;
use guardedsleep_core::invite::InviteMailbox;
use guardedsleep_core::link::LinkEvent;
use guardedsleep_core::mailbox::MailboxKind;
use guardedsleep_core::protocol::Role;

fn set(urls: &[(MailboxKind, &str)]) -> Vec<InviteMailbox> {
    urls.iter()
        .map(|(kind, url)| InviteMailbox {
            kind: *kind,
            url: (*url).to_owned(),
        })
        .collect()
}

fn updates(w: &World, n: usize) -> Vec<Vec<InviteMailbox>> {
    w.nodes[n]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::MailboxesUpdated { mailboxes } => Some(mailboxes.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_baby_sends_its_mailbox_set_after_verification_and_the_parent_stores_it() {
    let mut w = World::empty();
    let mut baby = cfg(Role::Baby, &PSK_A);
    let sent = set(&[
        (MailboxKind::Relay, "wss://relay.example"),
        (MailboxKind::Lan, "ws://192.168.1.5:8787"),
    ]);
    baby.mailboxes = sent.clone();
    w.add_node(baby);
    w.add_node(cfg(Role::Parent, &PSK_A));
    w.connect_pair();
    assert_eq!(updates(&w, PARENT), vec![sent.clone()]);
    // After a lost attempt the next verification sends it again.
    w.outage(BABY, 40_000, 30_000);
    assert_eq!(updates(&w, PARENT), vec![sent.clone(), sent]);
    assert!(updates(&w, BABY).is_empty());
}

#[test]
fn an_invalid_mailbox_set_is_never_sent_or_stored() {
    let mut w = World::empty();
    let mut baby = cfg(Role::Baby, &PSK_A);
    // A LAN mailbox must be a private address; this one is public.
    baby.mailboxes = set(&[
        (MailboxKind::Relay, "wss://relay.test"),
        (MailboxKind::Lan, "ws://8.8.8.8:1234"),
    ]);
    w.add_node(baby);
    w.add_node(cfg(Role::Parent, &PSK_A));
    w.connect_pair();
    assert!(updates(&w, PARENT).is_empty());
}

#[test]
fn a_received_set_that_breaks_the_invite_rules_is_dropped() {
    let mut w = World::connected();
    // The baby's own (valid) set arrived with the verification; only what follows is counted.
    let before = updates(&w, PARENT).len();
    let bad = serde_json::json!({
        "type": "mailboxes", "v": 3,
        "mailboxes": [{"kind": "lan", "url": "ws://8.8.8.8:1234"}]
    })
    .to_string();
    w.inject_data(PARENT, &bad);
    let too_many = serde_json::json!({
        "type": "mailboxes", "v": 3,
        "mailboxes": (0..7).map(|i| serde_json::json!({"kind":"relay","url":format!("wss://r{i}.example")})).collect::<Vec<_>>()
    })
    .to_string();
    w.inject_data(PARENT, &too_many);
    assert_eq!(updates(&w, PARENT).len(), before);
}

#[test]
fn only_the_parent_takes_a_mailbox_update_and_only_the_baby_a_secret() {
    let mut w = World::connected();
    let m = w.mark(BABY);
    let update = serde_json::json!({
        "type": "mailboxes", "v": 3,
        "mailboxes": [{"kind": "relay", "url": "wss://relay.example"}]
    })
    .to_string();
    w.inject_data(BABY, &update);
    assert!(updates(&w, BABY).is_empty());
    let pin = serde_json::json!({
        "type": "parent_pin", "v": 3, "secret": "00".repeat(32), "name": "x"
    })
    .to_string();
    // A different secret reaches a baby that pinned another one: refused, not re-pinned.
    w.inject_data(BABY, &pin);
    assert_eq!(pinned(&w, BABY).len(), 1);
    assert!(w.count_events(BABY, m, failed("parent_secret_mismatch")) >= 1);
}
