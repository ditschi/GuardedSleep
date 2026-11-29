//! The `only_local` switch: the project mailbox is never opened or adopted.

use super::common::*;
use crate::link::*;
use crate::protocol::Role;

#[test]
fn only_local_never_opens_the_project_mailbox() {
    let mut l = Link::new(only_local_cfg(Role::Parent)).unwrap();
    let a = l.handle(0, LinkInput::Start { entropy: 42 });
    assert_eq!(opened(&a), vec!["wss://own.test".to_owned()]);
    // Later ticks never reach for it either.
    let mut all = Vec::new();
    for t in 1..200u64 {
        all.extend(l.handle(t * 1_000, LinkInput::Tick));
    }
    assert!(
        opened(&all).iter().all(|u| u == "wss://own.test"),
        "{:?}",
        opened(&all)
    );
    // With the switch off the whole set opens.
    let mut c = only_local_cfg(Role::Parent);
    c.only_local = false;
    let mut l = Link::new(c).unwrap();
    let a = l.handle(0, LinkInput::Start { entropy: 42 });
    assert_eq!(opened(&a).len(), 2);
}

#[test]
fn only_local_ignores_a_project_entry_in_a_mailbox_update() {
    let mut l = Link::new(only_local_cfg(Role::Parent)).unwrap();
    let mut out = Vec::new();
    l.on_mailbox_update(
        &[
            relay("wss://gs.PROJECT.test/signaling"),
            relay("wss://new.test"),
        ],
        &mut out,
    );
    assert_eq!(l.cfg.mailboxes, vec![relay("wss://new.test")]);
    assert!(out.iter().any(|a| matches!(
        a,
        LinkAction::Emit {
            event: LinkEvent::MailboxesUpdated { mailboxes }
        } if *mailboxes == vec![relay("wss://new.test")]
    )));
    // An update with only the project server is dropped whole; the set stays.
    let mut out = Vec::new();
    l.on_mailbox_update(&[relay("wss://gs.project.test/x")], &mut out);
    assert!(out.is_empty());
    assert_eq!(l.cfg.mailboxes, vec![relay("wss://new.test")]);
    // The next start opens the new set, not the project server.
    let a = l.handle(0, LinkInput::Start { entropy: 1 });
    assert_eq!(opened(&a), vec!["wss://new.test".to_owned()]);
}

#[test]
fn without_the_switch_an_update_with_the_project_entry_is_kept() {
    let mut c = only_local_cfg(Role::Parent);
    c.only_local = false;
    let mut l = Link::new(c).unwrap();
    let mut out = Vec::new();
    l.on_mailbox_update(&[relay("wss://gs.project.test/signaling")], &mut out);
    assert_eq!(
        l.cfg.mailboxes,
        vec![relay("wss://gs.project.test/signaling")]
    );
}

#[test]
fn the_baby_does_not_send_the_project_entry_to_the_parent() {
    let l = Link::new(only_local_cfg(Role::Baby)).unwrap();
    assert_eq!(l.cfg.mailboxes, vec![relay("wss://own.test")]);
}
