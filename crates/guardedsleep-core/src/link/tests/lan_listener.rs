//! The mailbox set around the baby's own LAN listener entry: one LAN entry of the listener, the
//! set capped at six, and the parent's merge dropping the stale address.

use super::common::*;
use crate::invite::{InviteMailbox, MAX_MAILBOXES};
use crate::link::*;
use crate::mailbox::MailboxKind;
use crate::protocol::Role;

fn lan(url: &str) -> InviteMailbox {
    InviteMailbox {
        kind: MailboxKind::Lan,
        url: url.into(),
    }
}

#[test]
fn the_parent_drops_the_stale_lan_entry_when_the_baby_sends_its_new_one() {
    let mut c = cfg(Role::Parent);
    c.mailboxes = vec![relay("wss://relay.test"), lan("ws://192.168.1.20:8787")];
    let mut l = Link::new(c).unwrap();
    let mut out = Vec::new();
    l.on_mailbox_update(
        &[lan("ws://192.168.1.77:8787"), relay("wss://relay.test")],
        &mut out,
    );
    assert_eq!(
        l.cfg.mailboxes,
        vec![lan("ws://192.168.1.77:8787"), relay("wss://relay.test")]
    );
}

/// A started baby with `mailboxes` that was told its listener is at 192.168.1.20:8787.
fn listening_baby(mailboxes: Vec<InviteMailbox>) -> Link {
    let mut c = cfg(Role::Baby);
    c.mailboxes = mailboxes;
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 1 });
    let host = "192.168.1.20".into();
    l.handle(1, LinkInput::LanListener { host, port: 8787 });
    l
}

#[test]
fn a_full_set_keeps_the_listener_and_drops_the_last_entry() {
    let full = (0..MAX_MAILBOXES)
        .map(|i| relay(&format!("wss://r{i}.test")))
        .collect();
    let set = listening_baby(full).update_set();
    assert_eq!(set.len(), MAX_MAILBOXES);
    assert_eq!(set[0], lan("ws://192.168.1.20:8787"));
    assert_eq!(set[MAX_MAILBOXES - 1], relay("wss://r4.test"));
}

#[test]
fn the_same_address_twice_is_one_entry() {
    let set = listening_baby(vec![lan("ws://192.168.1.20:8787")]).update_set();
    assert_eq!(set, vec![lan("ws://192.168.1.20:8787")]);
}
