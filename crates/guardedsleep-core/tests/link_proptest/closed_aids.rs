//! A device remembers at most 8 closed attempts (`link-supervision`, "Answers name their offer").
//!
//! Observed on the parent: the baby offers with `n` successive attempt ids, each replacing the
//! one before. A late offer of any of the 8 most recently closed attempts is dropped; the
//! 9th most recent was evicted and is taken again.

use crate::common::{PSK_A, SealedPeer, cfg, handshake, signal_frame};
use guardedsleep_core::envelope::MessageClass;
use guardedsleep_core::link::{Link, LinkAction, LinkInput};
use guardedsleep_core::protocol::Role;
use proptest::prelude::*;
use serde_json::{Value, json};

const OFFER_SDP: &str = "v=0\r\nm=audio 9 X 1\r\na=sendonly\r\nm=audio 9 X 1\r\na=recvonly\r\na=fingerprint:sha-256 AA\r\n";

fn aid(base: u64, i: u64) -> String {
    format!("{:032x}", u128::from(base) + u128::from(i) + 1)
}

fn offer(aid: &str) -> Value {
    json!({"type":"sdp","aid":aid,"sdp":{"type":"offer","sdp":OFFER_SDP}})
}

fn creates_attempt(acts: &[LinkAction]) -> bool {
    acts.iter()
        .any(|a| matches!(a, LinkAction::CreateAttempt { .. }))
}

/// A parent `Link` that confirmed the baby's client id "b".
fn parent_with_a_baby() -> (Link, SealedPeer) {
    let mut link = Link::new(cfg(Role::Parent, &PSK_A)).expect("config");
    let room = link.room_id().to_owned();
    link.handle(0, LinkInput::Start { entropy: 5 });
    link.handle(1, LinkInput::MailboxOpened { id: 0 });
    let welcome = json!({"type":"welcome","clientId":"p","roomId":room});
    link.handle(
        2,
        LinkInput::MailboxFrame {
            id: 0,
            bytes: welcome.to_string(),
        },
    );
    let members = json!({"type":"members","peers":[
        {"clientId":"b","role":"baby"},{"clientId":"p","role":"parent"}]});
    link.handle(
        3,
        LinkInput::MailboxFrame {
            id: 0,
            bytes: members.to_string(),
        },
    );
    let mut baby = SealedPeer::new(Role::Baby, &PSK_A, 21);
    handshake(&mut link, 3, &mut baby, "b");
    (link, baby)
}

proptest! {
    // spec: link-supervision/answers-name-their-offer
    #[test]
    #[ignore = "red: closed attempts never resumed - the core remembers no closed aid"]
    fn at_most_the_last_8_closed_attempts_are_remembered(
        base in 0u64..1_000_000,
        n in 10u64..=14,
        age in 1u64..=8,
    ) {
        let (mut link, mut baby) = parent_with_a_baby();
        for i in 1..=n {
            let sent = baby.say(MessageClass::Description, &offer(&aid(base, i)));
            let acts = link.handle(4 + i, signal_frame("b", &sent));
            prop_assert!(creates_attempt(&acts), "offer {i} starts an attempt");
        }
        let live = link.live_attempt();
        // A late offer of one of the 8 most recently closed attempts is dropped.
        let sent = baby.say(MessageClass::Description, &offer(&aid(base, n - age)));
        let acts = link.handle(100, signal_frame("b", &sent));
        prop_assert!(!creates_attempt(&acts), "closed attempt {} is remembered", n - age);
        prop_assert_eq!(link.live_attempt(), live);
        // The 9th most recent was evicted: the list never grows past 8.
        let sent = baby.say(MessageClass::Description, &offer(&aid(base, n - 9)));
        let acts = link.handle(101, signal_frame("b", &sent));
        prop_assert!(creates_attempt(&acts), "attempt {} was evicted", n - 9);
    }
}
