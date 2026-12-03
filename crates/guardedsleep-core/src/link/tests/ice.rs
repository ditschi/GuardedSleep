//! The ICE servers a relay mailbox hands out for an attempt.

use super::common::*;
use crate::invite::InviteMailbox;
use crate::link::*;
use crate::mailbox::MailboxKind;
use crate::protocol::Role;
use serde_json::json;

#[test]
fn each_relay_without_a_set_gets_its_builtin_stun_and_a_lan_only_pairing_gets_nothing() {
    let (mut l, _) = two_relays(Role::Baby);
    let list = clocked(&mut l, at(0)).ice_servers();
    let urls: Vec<_> = list.iter().flat_map(|s| s.urls.clone()).collect();
    assert_eq!(urls, vec!["stun:one.test:3478", "stun:two.test:3478"]);
    assert!(list.iter().all(|s| s.credential.is_none()));

    let mut c = cfg(Role::Baby);
    c.mailboxes = vec![InviteMailbox {
        kind: MailboxKind::Lan,
        url: "ws://192.168.1.5:8787".into(),
    }];
    let mut lan = Link::new(c).unwrap();
    lan.handle(0, LinkInput::Start { entropy: 1 });
    assert!(clocked(&mut lan, at(0)).ice_servers().is_empty());
}

#[test]
fn the_attempt_list_is_the_union_of_the_valid_sets_with_a_fallback_per_relay() {
    let (mut l, _) = two_relays(Role::Baby);
    join_all(&mut l, at(1_000), &[0, 1]);
    frame(&mut l, at(1_000), 0, turn("one.test", "100:a", 600));
    let list = clocked(&mut l, at(2_000)).ice_servers();
    // Relay one: its TURN set; relay two: no set, so its STUN fallback.
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].username.as_deref(), Some("100:a"));
    assert_eq!(list[1].urls, vec!["stun:two.test:3478"]);
    frame(&mut l, at(3_000), 1, turn("two.test", "200:b", 600));
    let list = clocked(&mut l, at(4_000)).ice_servers();
    let users: Vec<_> = list.iter().map(|s| s.username.as_deref()).collect();
    assert_eq!(users, vec![Some("100:a"), Some("200:b")]);
    // The CreateAttempt action carries it and prints no credential.
    let act = LinkAction::CreateAttempt {
        attempt: 1,
        offerer: true,
        ice_servers: list,
    };
    let shown = format!("{act:?}");
    assert!(
        !shown.contains("S3CRET") && !shown.contains("100:a"),
        "{shown}"
    );
}

#[test]
fn a_foreign_host_set_is_dropped_whole_and_an_expired_set_is_not_attached() {
    let (mut l, _) = started(Role::Baby);
    join_all(&mut l, at(1_000), &[0]);
    let mut f = turn("relay.test", "100:a", 600);
    f["urls"] = json!(["turn:relay.test:3478", "turn:other.test:3478"]);
    frame(&mut l, at(1_000), 0, f);
    let list = clocked(&mut l, at(1_001)).ice_servers();
    assert_eq!(list.len(), 1);
    assert!(list[0].credential.is_none(), "fallback only");
    // A 60 s set received at 10 s is offered until 40 s (receipt + ttl - 30 s).
    frame(&mut l, at(10_000), 0, turn("relay.test", "100:a", 60));
    assert!(
        clocked(&mut l, at(40_000)).ice_servers()[0]
            .credential
            .is_some()
    );
    let late = clocked(&mut l, at(40_001)).ice_servers();
    assert!(late.iter().all(|s| s.credential.is_none()));
    assert_eq!(late[0].urls, vec!["stun:relay.test:3478"]);
}

#[test]
fn a_set_survives_a_reconnect_and_ice_servers_before_the_welcome_are_ignored() {
    let (mut l, _) = started(Role::Baby);
    l.handle(1_000, LinkInput::MailboxOpened { id: 0 });
    frame(&mut l, at(1_000), 0, turn("relay.test", "100:a", 600));
    assert!(
        clocked(&mut l, at(1_001)).ice_servers()[0]
            .credential
            .is_none(),
        "not joined yet"
    );
    join_all(&mut l, at(1_000), &[0]);
    frame(&mut l, at(1_000), 0, turn("relay.test", "100:a", 600));
    l.handle(
        2_000,
        LinkInput::MailboxClosed {
            id: 0,
            reason: "x".into(),
        },
    );
    assert!(
        clocked(&mut l, at(3_000)).ice_servers()[0]
            .credential
            .is_some()
    );
}

#[test]
fn default_install_asks_only_the_project_server_for_stun_and_turn() {
    // spec: signaling-relay/default-install
    let mut c = cfg(Role::Baby);
    c.mailboxes = vec![relay("wss://gs.project.test/signaling")];
    c.project_host = Some("gs.project.test".into());
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 42 });
    join_all(&mut l, at(1_000), &[0]);
    frame(&mut l, at(1_000), 0, turn("gs.project.test", "100:a", 600));
    let list = clocked(&mut l, at(2_000)).ice_servers();
    assert!(!list.is_empty());
    for url in list.iter().flat_map(|s| s.urls.iter()) {
        let host = url.split(':').nth(1).unwrap();
        assert_eq!(host, "gs.project.test", "{url}");
    }
}

#[test]
fn only_local_without_an_own_relay_offers_no_stun_or_turn() {
    // spec: signaling-relay/public-stun-not-chosen
    let mut c = only_local_cfg(Role::Baby);
    c.mailboxes = vec![relay("wss://gs.project.test/signaling")];
    let mut l = Link::new(c).unwrap();
    let a = l.handle(0, LinkInput::Start { entropy: 42 });
    assert!(opened(&a).is_empty(), "{:?}", opened(&a));
    assert!(clocked(&mut l, at(1_000)).ice_servers().is_empty());
}
