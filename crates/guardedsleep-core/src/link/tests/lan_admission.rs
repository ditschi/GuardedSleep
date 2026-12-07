//! A LAN mailbox joins a Required relay: it answers the `challenge` with `admit` (no room id)
//! instead of sending `hello`, and its `welcome` carries no room id either
//! (`offline-lan`, "Admission on LAN relays").

use super::common::*;
use crate::invite::InviteMailbox;
use crate::link::*;
use crate::mailbox::{MailboxKind, MailboxState};
use crate::pairing::{AdmissionChallenge, admission_mac, derive_admission_key};
use crate::protocol::Role;
use serde_json::{Value, json};

const NONCE: &str = "AAAAAAAAAAAAAAAAAAAAAA";
const LAN: &str = "ws://192.168.1.20:8787";

fn lan_link(role: Role) -> Link {
    let mut c = cfg(role);
    c.mailboxes = vec![
        InviteMailbox {
            kind: MailboxKind::Lan,
            url: LAN.into(),
        },
        relay("wss://relay.test"),
    ];
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 42 });
    l
}

fn sent(actions: &[LinkAction], id: u32) -> Vec<Value> {
    actions
        .iter()
        .filter_map(|a| match a {
            LinkAction::MailboxSend { id: i, frame } if *i == id => {
                serde_json::from_str(frame).ok()
            }
            _ => None,
        })
        .collect()
}

fn kinds(frames: &[Value]) -> Vec<&str> {
    frames.iter().filter_map(|f| f["type"].as_str()).collect()
}

fn challenge(l: &mut Link, id: u32, nonce: &str) -> Vec<LinkAction> {
    l.handle(
        2,
        LinkInput::MailboxFrame {
            id,
            bytes: json!({"type":"challenge","nonce":nonce}).to_string(),
        },
    )
}

#[test]
fn a_lan_mailbox_sends_no_hello_and_answers_the_challenge_with_admit() {
    let mut l = lan_link(Role::Baby);
    let opened = l.handle(1, LinkInput::MailboxOpened { id: 0 });
    assert!(
        sent(&opened, 0).is_empty(),
        "a Required relay is joined with `admit`, never with `hello`"
    );

    let admit = sent(&challenge(&mut l, 0, NONCE), 0);
    assert_eq!(kinds(&admit), ["admit"]);
    let key = derive_admission_key(&[3u8; 32]);
    let mac = admission_mac(
        &key,
        &AdmissionChallenge {
            nonce: NONCE,
            role: Role::Baby,
        },
    );
    assert_eq!(admit[0]["mac"].as_str(), mac.as_deref());
    assert_eq!(admit[0]["role"], "baby");
    assert!(admit[0].get("roomId").is_none(), "no room id on the LAN");
}

#[test]
fn a_welcome_without_room_id_joins_a_lan_mailbox() {
    let mut l = lan_link(Role::Parent);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    challenge(&mut l, 0, NONCE);
    frame(&mut l, at(3), 0, json!({"type":"welcome","clientId":"x"}));
    assert_eq!(l.mb.relays[0].state, MailboxState::Joined);
}

#[test]
fn a_relay_mailbox_still_says_hello_and_ignores_a_challenge() {
    let mut l = lan_link(Role::Baby);
    let opened = l.handle(1, LinkInput::MailboxOpened { id: 1 });
    assert_eq!(kinds(&sent(&opened, 1)), ["hello"]);
    assert!(sent(&challenge(&mut l, 1, NONCE), 1).is_empty());
}

#[test]
fn a_relay_welcome_without_room_id_does_not_join() {
    let mut l = lan_link(Role::Baby);
    l.handle(1, LinkInput::MailboxOpened { id: 1 });
    frame(&mut l, at(2), 1, json!({"type":"welcome","clientId":"x"}));
    assert_eq!(l.mb.relays[1].state, MailboxState::Open);
}

#[test]
fn only_the_first_challenge_of_a_connection_is_answered() {
    let mut l = lan_link(Role::Baby);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    assert_eq!(kinds(&sent(&challenge(&mut l, 0, NONCE), 0)), ["admit"]);
    assert!(sent(&challenge(&mut l, 0, "BBBBBBBBBBBBBBBBBBBBBB"), 0).is_empty());
}

#[test]
fn a_malformed_challenge_is_not_answered() {
    let mut l = lan_link(Role::Baby);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    assert!(sent(&challenge(&mut l, 0, "short"), 0).is_empty());
}

/// A relay in Open mode (the dev server, a local PC server in the browser) never sends a
/// `challenge`. A LAN mailbox that heard none within the grace falls back to `hello`, or an
/// invite carrying such an address would never join.
#[test]
fn a_lan_mailbox_that_hears_no_challenge_falls_back_to_hello() {
    let mut l = lan_link(Role::Parent);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    let early = sent(&l.handle(500, LinkInput::Tick), 0);
    assert!(early.is_empty(), "the challenge may still be on its way");
    let late = sent(&l.handle(2_000, LinkInput::Tick), 0);
    assert_eq!(kinds(&late), ["hello"]);
    let again = sent(&l.handle(2_500, LinkInput::Tick), 0);
    assert!(kinds(&again).iter().all(|k| *k != "hello"), "only once");
}

#[test]
fn a_lan_mailbox_that_answered_a_challenge_never_sends_hello() {
    let mut l = lan_link(Role::Parent);
    l.handle(1, LinkInput::MailboxOpened { id: 0 });
    challenge(&mut l, 0, NONCE);
    let late = sent(&l.handle(2_000, LinkInput::Tick), 0);
    assert!(kinds(&late).iter().all(|k| *k != "hello"));
}
