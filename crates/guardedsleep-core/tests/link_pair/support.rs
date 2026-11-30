//! Helpers of the hand-driven `Link` tests.

use crate::common::*;
use guardedsleep_core::link::{Link, LinkAction, LinkInput};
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
