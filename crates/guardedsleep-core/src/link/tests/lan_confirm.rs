//! A discovered LAN address becomes part of the pairing only after the paired peer proved itself
//! on it with a sealed message. `welcome` proves nothing about the relay: a rogue advertiser can
//! send one without checking the admission MAC (`offline-lan`, "Discovery limits and residual
//! exposure").

use super::common::*;
use crate::invite::InviteMailbox;
use crate::link::*;
use crate::mailbox::{MailboxKind, MailboxState};
use crate::protocol::Role;
use serde_json::{Value, json};

const A: &str = "ws://192.168.1.30:8787";
const B: &str = "ws://192.168.1.31:8787";
const NONCE: &str = "AAAAAAAAAAAAAAAAAAAAAA";

fn candidate(l: &mut Link, now: u64, host: &str) -> Vec<LinkAction> {
    let host = host.to_owned();
    l.handle(now, LinkInput::LanCandidate { host, port: 8787 })
}

fn open_id(actions: &[LinkAction], url: &str) -> Option<u32> {
    actions.iter().find_map(|a| match a {
        LinkAction::OpenMailbox { id, url: u, .. } if u == url => Some(*id),
        _ => None,
    })
}

/// Opens candidate `id`, answers its challenge and sends a bare `welcome`, as a rogue would.
fn rogue_welcome(l: &mut Link, now: u64, id: u32) -> Vec<LinkAction> {
    l.handle(now, LinkInput::MailboxOpened { id });
    frame(l, at(now), id, json!({"type":"challenge","nonce":NONCE}));
    let bytes = json!({"type":"welcome","clientId":"x"}).to_string();
    l.handle(now, LinkInput::MailboxFrame { id, bytes })
}

/// The `signal` payload of the baby's unsolicited `here` for a parent member of mailbox 0.
fn baby_here_payload() -> Value {
    let (mut baby, _) = started(Role::Baby);
    join_all(&mut baby, at(1), &[0]);
    let peers = json!([{"clientId":"x","role":"baby"}, {"clientId":"p1","role":"parent"}]);
    let members = json!({"type":"members","peers":peers}).to_string();
    let mut sent = baby.handle(
        2,
        LinkInput::MailboxFrame {
            id: 0,
            bytes: members,
        },
    );
    sent.extend(baby.handle(3_000, LinkInput::Tick));
    sent.iter()
        .find_map(|a| match a {
            LinkAction::MailboxSend { frame, .. } => {
                let v: Value = serde_json::from_str(frame).ok()?;
                v.get("payload").filter(|p| p.get("env").is_some()).cloned()
            }
            _ => None,
        })
        .expect("the baby sends a sealed message to a parent member")
}

fn mailboxes_updated(actions: &[LinkAction]) -> bool {
    actions
        .iter()
        .any(|a| format!("{a:?}").contains("MailboxesUpdated"))
}

#[test]
fn a_bare_welcome_confirms_and_stores_nothing() {
    let (mut l, _) = started(Role::Parent);
    let id = open_id(&candidate(&mut l, 1_000, "192.168.1.30"), A).unwrap();
    let a = rogue_welcome(&mut l, 1_100, id);
    assert_eq!(l.mb.relays[id as usize].state, MailboxState::Joined);
    assert!(!mailboxes_updated(&a));
    assert!(!l.cfg.mailboxes.iter().any(|m| m.url == A));
    assert!(l.mb.relays[id as usize].candidate, "still unconfirmed");
}

#[test]
fn a_sealed_message_of_the_peer_on_that_mailbox_confirms_the_candidate() {
    let payload = baby_here_payload();
    let (mut l, _) = started(Role::Parent);
    let id = open_id(&candidate(&mut l, 1_000, "192.168.1.30"), A).unwrap();
    rogue_welcome(&mut l, 1_100, id);
    let bytes = json!({"type":"signal","from":"p9","payload":payload}).to_string();
    let a = l.handle(1_200, LinkInput::MailboxFrame { id, bytes });
    assert!(mailboxes_updated(&a), "{a:?}");
    assert!(l.cfg.mailboxes.iter().any(|m| m.url == A));
    assert!(!l.mb.relays[id as usize].candidate);
}

#[test]
fn a_joined_candidate_without_a_verified_peer_closes_after_ten_seconds() {
    let (mut l, _) = started(Role::Parent);
    let id = open_id(&candidate(&mut l, 1_000, "192.168.1.30"), A).unwrap();
    rogue_welcome(&mut l, 1_100, id);
    let early = l.handle(10_000, LinkInput::Tick);
    assert!(
        !early
            .iter()
            .any(|a| matches!(a, LinkAction::CloseMailbox { .. }))
    );
    let late = l.handle(11_200, LinkInput::Tick);
    assert!(
        late.iter()
            .any(|a| matches!(a, LinkAction::CloseMailbox { id: i } if *i == id)),
        "{late:?}"
    );
    assert!(!l.cfg.mailboxes.iter().any(|m| m.url == A));
}

#[test]
fn a_joined_unconfirmed_candidate_does_not_block_the_other_candidates() {
    let (mut l, _) = started(Role::Parent);
    let id = open_id(&candidate(&mut l, 1_000, "192.168.1.30"), A).unwrap();
    rogue_welcome(&mut l, 1_100, id);
    let b = candidate(&mut l, 1_200, "192.168.1.31");
    assert!(open_id(&b, B).is_some(), "{b:?}");
}

#[test]
fn the_baby_never_opens_its_own_listener_address() {
    let mut c = cfg(Role::Baby);
    c.mailboxes = vec![
        InviteMailbox {
            kind: MailboxKind::Lan,
            url: A.into(),
        },
        relay("wss://relay.test"),
    ];
    let mut l = Link::new(c).unwrap();
    let start = l.handle(0, LinkInput::Start { entropy: 1 });
    // The platform learns its address after the first sockets opened: that one closes.
    let host = "192.168.1.30".to_owned();
    let own = l.handle(
        1,
        LinkInput::LanListener {
            host,
            port: 8787,
            join: false,
        },
    );
    if let Some(id) = open_id(&start, A) {
        assert!(
            own.iter()
                .any(|a| matches!(a, LinkAction::CloseMailbox { id: i } if *i == id)),
            "{own:?}"
        );
    }
    for t in (500..20_000).step_by(500) {
        let a = l.handle(t, LinkInput::Tick);
        assert!(open_id(&a, A).is_none(), "reopened at {t}");
    }
}
