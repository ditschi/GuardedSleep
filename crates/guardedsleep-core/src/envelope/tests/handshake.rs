//! The challenge handshake: simultaneous starts and a lost final echo.

use super::common::{Pair, rng};
use crate::envelope::units::{Challenge, Seq};
use crate::envelope::{
    CHALLENGE_LEN, ECHO_MIN_INTERVAL_MS, MessageClass, NO_CHALLENGE, REPLY_BUDGET, SessionId,
};
use crate::time::MonoMs;

#[test]
fn the_challenge_handshake_confirms_both_sessions() {
    // Pair::confirmed asserts every step.
    let _ = Pair::confirmed();
}

#[test]
fn simultaneous_announcements_still_confirm() {
    let mut p = Pair::new(rng(11), rng(12));
    let hb = p.baby_announces();
    let hp = p.parent_announces();
    // Each answers the other's announcement with a challenge; the answers cross.
    let ob = p.baby_opens_at(MonoMs::new(0), &hp).unwrap();
    let op = p.parent_opens_at(MonoMs::new(0), &hb).unwrap();
    let rb1 = p.baby_replies(&ob.reply.unwrap());
    let rp1 = p.parent_replies(&op.reply.unwrap());
    // Each now holds the other's answer: it carries a challenge to echo; ours stays open.
    let ob2 = p.baby_opens_at(MonoMs::new(1), &rp1).unwrap();
    let op2 = p.parent_opens_at(MonoMs::new(1), &rb1).unwrap();
    assert!(!ob2.confirmed && !op2.confirmed);
    let xb = p.baby_replies(&ob2.reply.unwrap());
    let xp = p.parent_replies(&op2.reply.unwrap());
    // The echoes close the loop on both sides.
    assert!(p.baby_opens_at(MonoMs::new(2), &xp).unwrap().confirmed);
    assert!(p.parent_opens_at(MonoMs::new(2), &xb).unwrap().confirmed);
    assert_eq!(p.baby.peer_session(), Some(p.parent.own_session()));
    assert_eq!(p.parent.peer_session(), Some(p.baby.own_session()));
}

#[test]
fn a_lost_final_echo_is_repaired_by_one_repeat() {
    let mut p = Pair::new(rng(21), rng(22));
    let h1 = p.baby_announces();
    let r1 = p
        .parent_opens_at(MonoMs::new(0), &h1)
        .unwrap()
        .reply
        .unwrap();
    let s1 = p.parent_replies(&r1);
    let r2 = p.baby_opens_at(MonoMs::new(1), &s1).unwrap().reply.unwrap();
    let s2 = p.baby_replies(&r2);
    // The parent confirms the baby and answers with the final echo, which is lost.
    let o3 = p.parent_opens_at(MonoMs::new(2), &s2).unwrap();
    assert!(o3.confirmed);
    let _lost = p.parent_replies(&o3.reply.unwrap());
    assert_eq!(p.baby.peer_session(), None);
    // The baby repeats its `here` with the challenge it is still waiting on.
    let repeat = p.baby_replies(&r2);
    let o4 = p.parent_opens_at(MonoMs::new(3_000), &repeat).unwrap();
    assert!(!o4.confirmed);
    let echo = o4.reply.expect("echoed again");
    assert_eq!((echo.challenge, echo.echo), (NO_CHALLENGE, r2.challenge));
    let again = p.parent_replies(&echo);
    // One repeat later the baby confirms the parent.
    assert!(
        p.baby_opens_at(MonoMs::new(3_001), &again)
            .unwrap()
            .confirmed
    );
    assert_eq!(p.baby.peer_session(), Some(p.parent.own_session()));
    // A second repeat within 5 s gets no echo; after 5 s it does.
    let r3 = p.baby_replies(&r2);
    assert!(
        p.parent_opens_at(MonoMs::new(4_000), &r3)
            .unwrap()
            .reply
            .is_none()
    );
    let r4 = p.baby_replies(&r2);
    assert!(
        p.parent_opens_at(MonoMs::new(8_001), &r4)
            .unwrap()
            .reply
            .is_some()
    );
    // A plain `here` from the confirmed peer (no challenge) is never echoed.
    let plain = p.baby_announces();
    assert!(
        p.parent_opens_at(MonoMs::new(20_000), &plain)
            .unwrap()
            .reply
            .is_none()
    );
}

#[test]
fn repeated_echoes_count_in_the_reply_budget() {
    let mut p = Pair::confirmed();
    p.t = 100_000;
    let ch = [0x5A; CHALLENGE_LEN];
    let mut echoed = 0;
    for i in 0..30u8 {
        p.t += ECHO_MIN_INTERVAL_MS;
        let s = p
            .baby_forges(MessageClass::Here, Seq(100 + u32::from(i)), 0xC0 + i)
            .to(SessionId::NONE)
            .challenge(Challenge(ch))
            .seal(&p.k);
        if p.parent_opens(&s).unwrap().reply.is_some() {
            echoed += 1;
        }
    }
    // 30 repeats over 150 s: only the budget (shared with the handshake replies) limits them.
    assert!(echoed <= REPLY_BUDGET, "{echoed}");
    assert!(echoed >= REPLY_BUDGET - 3, "{echoed}");
}
