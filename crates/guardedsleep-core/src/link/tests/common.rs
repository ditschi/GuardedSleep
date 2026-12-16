//! Shared fixtures: configs, a started link and the frames of a relay mailbox.

use crate::invite::InviteMailbox;
use crate::link::*;
use crate::mailbox::MailboxId;
use crate::mailbox::MailboxKind;
use crate::pairing::encode_psk;
use crate::protocol::{DataMessage, Role};
use crate::time::MonoMs;
use serde_json::json;

/// A reading of the monotonic clock, as the tests hand it to the link.
pub fn at(ms: u64) -> MonoMs {
    MonoMs::new(ms)
}

pub fn cfg(role: Role) -> LinkConfig {
    let mut c = LinkConfig::with_defaults(role, encode_psk(&[3u8; 32]), &[7u8; 32]);
    c.mailboxes = vec![InviteMailbox {
        kind: MailboxKind::Relay,
        url: "wss://relay.test".into(),
    }];
    // A resumed run: the parent escalates to level 2 and 3 (the not-connected chain has its own
    // tests in `tests/link_pair/chain.rs`).
    c.connected_since_start = true;
    c
}

pub fn started(role: Role) -> (Link, Vec<LinkAction>) {
    let mut l = Link::new(cfg(role)).unwrap();
    let a = l.handle(0, LinkInput::Start { entropy: 42 });
    (l, a)
}

pub fn relay(url: &str) -> InviteMailbox {
    InviteMailbox {
        kind: MailboxKind::Relay,
        url: url.into(),
    }
}

pub fn only_local_cfg(role: Role) -> LinkConfig {
    let mut c = cfg(role);
    c.mailboxes = vec![
        relay("wss://gs.project.test/signaling"),
        relay("wss://own.test"),
    ];
    c.only_local = true;
    c.project_host = Some("gs.project.test".into());
    c
}

pub fn opened(actions: &[LinkAction]) -> Vec<String> {
    actions
        .iter()
        .filter_map(|a| match a {
            LinkAction::OpenMailbox { url, .. } => Some(url.clone()),
            _ => None,
        })
        .collect()
}

/// Moves the core clock of `l` to `now`: `handle` does it with every input, and the internal
/// steps the tests call directly read it from there.
pub fn clocked(l: &mut Link, now: MonoMs) -> &mut Link {
    l.now = now.as_millis();
    l
}

pub fn frame(l: &mut Link, now: MonoMs, id: MailboxId, v: serde_json::Value) {
    l.handle(
        now.as_millis(),
        LinkInput::MailboxFrame {
            id,
            bytes: v.to_string(),
        },
    );
}

/// The relay's `welcome` for mailbox `id`, in the room of `l`.
pub fn welcome(l: &mut Link, now: MonoMs, id: MailboxId) {
    let room = l.room_id().to_owned();
    frame(
        l,
        now,
        id,
        json!({"type":"welcome","clientId":"x","roomId":room}),
    );
}

pub fn join_all(l: &mut Link, now: MonoMs, ids: &[MailboxId]) {
    for id in ids {
        l.handle(now.as_millis(), LinkInput::MailboxOpened { id: *id });
        welcome(l, now, *id);
    }
}

pub fn two_relays(role: Role) -> (Link, Vec<LinkAction>) {
    let mut c = cfg(role);
    c.mailboxes = vec![
        InviteMailbox {
            kind: MailboxKind::Relay,
            url: "wss://one.test".into(),
        },
        InviteMailbox {
            kind: MailboxKind::Relay,
            url: "wss://two.test".into(),
        },
        // A duplicate address is the same mailbox.
        InviteMailbox {
            kind: MailboxKind::Relay,
            url: "wss://two.test".into(),
        },
    ];
    let mut l = Link::new(c).unwrap();
    let a = l.handle(0, LinkInput::Start { entropy: 42 });
    (l, a)
}

pub fn turn(host: &str, user: &str, ttl: u64) -> serde_json::Value {
    json!({"type":"ice_servers","urls":[format!("stun:{host}:3478"), format!("turn:{host}:3478")],
        "username":user,"credential":"S3CRET","ttl":ttl})
}

/// A started parent link.
pub fn parent() -> Link {
    started(Role::Parent).0
}

/// The events among `actions`.
pub fn events(actions: Vec<LinkAction>) -> Vec<LinkEvent> {
    actions
        .into_iter()
        .filter_map(|a| match a {
            LinkAction::Emit { event } => Some(event),
            _ => None,
        })
        .collect()
}

/// A noise alert of the baby at `now`.
pub fn alert_message(now: MonoMs, probe: bool) -> DataMessage {
    DataMessage::NoiseAlert {
        rms: 0.5,
        t: now.as_millis() as f64,
        probe,
        event: None,
        reopen: None,
    }
}

/// A heartbeat in which the baby reports quiet.
pub fn quiet_heartbeat_message(now: MonoMs) -> DataMessage {
    DataMessage::Heartbeat {
        t: now.as_millis() as f64,
        seq: 1,
        battery: None,
        rms: None,
        loud: false,
        active: false,
        ack: None,
        ack_hold_ms: None,
    }
}

/// A heartbeat that reports loud, with the level shown or hidden.
pub fn loud_heartbeat_message(now: MonoMs, shown: bool) -> DataMessage {
    DataMessage::Heartbeat {
        t: now.as_millis() as f64,
        seq: 1,
        battery: None,
        rms: shown.then_some(0.5),
        loud: true,
        active: false,
        ack: None,
        ack_hold_ms: None,
    }
}
