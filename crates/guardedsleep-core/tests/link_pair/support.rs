//! Helpers of the hand-driven `Link` tests.

use crate::common::*;
use guardedsleep_core::envelope::MessageClass;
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

/// A `members` frame listing `peers` as (client id, role).
pub fn members_frame(peers: &[(&str, &str)]) -> LinkInput {
    let peers: Vec<Value> = peers
        .iter()
        .map(|(id, role)| json!({"clientId":id,"role":role}))
        .collect();
    frame(json!({"type":"members","peers":peers}))
}

/// A hand-driven parent whose attempt for the baby's `offer` payload is live and unverified. The
/// baby confirmed its session first, as a real one would.
pub fn parent_with_an_unverified_attempt(offer: &Value) -> (Link, SealedPeer, u32) {
    let (mut link, _) = joined_link(Role::Parent, "p");
    let mut baby = SealedPeer::new(Role::Baby, &PSK_A, 21);
    handshake(&mut link, 3, &mut baby, "b");
    let sent = baby.say(MessageClass::Description, offer);
    link.handle(4, signal_frame("b", &sent));
    let attempt = link.live_attempt().expect("parent created an attempt");
    (link, baby, attempt)
}
