//! Helpers of the hand-driven `Link` tests.

use crate::common::*;
use guardedsleep_core::link::{Link, LinkAction, LinkConfig, LinkInput};
use guardedsleep_core::protocol::Role;
use serde_json::{Value, json};

/// A heartbeat DataChannel message with sequence number `seq`.
pub fn hb(seq: u64) -> String {
    json!({"type":"heartbeat","v":3,"t":1,"seq":seq}).to_string()
}

fn frame(v: Value) -> LinkInput {
    LinkInput::MailboxFrame {
        id: 0,
        bytes: v.to_string(),
    }
}

/// A `Link` of `role` that joined the room as `own_id` next to a baby "b" and a parent "p". The
/// actions are those of the `members` frame.
pub fn joined_link(role: Role, own_id: &str) -> (Link, Vec<LinkAction>) {
    let mut link = Link::new(cfg(role, &PSK_A)).unwrap();
    let room = link.room_id().to_owned();
    link.handle(0, LinkInput::Start { entropy: 5 });
    link.handle(1, LinkInput::MailboxOpened { id: 0 });
    link.handle(
        2,
        frame(json!({"type":"welcome","clientId":own_id,"roomId":room})),
    );
    let members = json!({"type":"members","peers":[
        {"clientId":"b","role":"baby"},{"clientId":"p","role":"parent"}]});
    let acts = link.handle(3, frame(members));
    (link, acts)
}

/// The time of the last DataChannel message from `from` that reached its peer.
pub fn last_message_from(w: &World, from: usize) -> u64 {
    w.nodes[from]
        .data_sent
        .last()
        .map(|(t, _)| *t)
        .expect("the node sent a DataChannel message")
}

/// Steps one millisecond at a time until `until`, so a boundary is hit to the millisecond.
pub fn advance_ms_to(w: &mut World, until: u64) {
    while w.now < until {
        w.advance_by(1, 1);
    }
}

/// When `n` executed `close_attempt`, in order.
pub fn close_times(w: &World, n: usize) -> Vec<u64> {
    w.nodes[n]
        .attempt_log
        .iter()
        .filter(|(_, a)| matches!(a, LinkAction::CloseAttempt { .. }))
        .map(|(t, _)| *t)
        .collect()
}

/// A relay `error` frame with `code` on mailbox `id`.
pub fn relay_error(id: u32, code: &str) -> LinkInput {
    LinkInput::MailboxFrame {
        id,
        bytes: json!({"type":"error","code":code,"message":"x"}).to_string(),
    }
}

/// A link whose first `hello` is answered with `UNSUPPORTED_PROTOCOL`; the mailbox gets closed.
pub fn link_refused_at_hello(c: LinkConfig) -> Link {
    let mut link = Link::new(c).unwrap();
    link.handle(0, LinkInput::Start { entropy: 1 });
    link.handle(1, LinkInput::MailboxOpened { id: 0 });
    let acts = link.handle(2, relay_error(0, "UNSUPPORTED_PROTOCOL"));
    assert!(acts.contains(&LinkAction::CloseMailbox { id: 0 }));
    link
}
