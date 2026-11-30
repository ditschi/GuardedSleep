//! Challenges: expiry, reuse and reply limits.

use super::common::{Forged, Pair, sid};
use crate::envelope::units::{Challenge, Seq};
use crate::envelope::{
    CHALLENGE_MIN_INTERVAL_MS, CHALLENGE_VALID_MS, MessageClass, NO_CHALLENGE, OpenError,
    REPLY_BUDGET, REPLY_BUDGET_WINDOW_MS, SessionId,
};
use crate::protocol::Role;

#[test]
fn an_old_here_makes_one_challenge_reply_and_never_confirms() {
    let mut p = Pair::confirmed();
    let old_parent = sid(0x79);
    let stale = p.parent_intro(old_parent, 40);
    p.t += 20_000;
    let o = p.baby_opens(&stale).unwrap();
    let r = o.reply.expect("one bounded reply");
    assert_eq!(r.to, old_parent);
    assert_ne!(r.challenge, NO_CHALLENGE);
    assert!(!o.confirmed);
    // The same session again within the challenge's life: no second reply.
    let again = Forged::here(Role::Parent, old_parent, 41)
        .seq(Seq(1))
        .seal(&p.k);
    p.t += 10_000;
    assert!(p.baby_opens(&again).unwrap().reply.is_none());
    assert_eq!(p.baby.peer_session(), Some(p.parent.own_session()));
}

#[test]
fn a_dead_candidates_challenge_expires_and_may_be_asked_again() {
    let mut p = Pair::confirmed();
    let ghost = sid(0x7A);
    p.t += 20_000;
    let first = p.parent_intro(ghost, 50);
    assert!(p.baby_opens(&first).unwrap().reply.is_some());
    p.t += CHALLENGE_VALID_MS + 1;
    let second = Forged::here(Role::Parent, ghost, 51).seq(Seq(1)).seal(&p.k);
    assert!(p.baby_opens(&second).unwrap().reply.is_some());
}

/// A ghost parent introduces itself to the baby, and the baby's challenge is returned after
/// `delay_ms`. Returns the pair, the ghost and the answer (an echo of that challenge).
fn answered_after(
    delay_ms: u64,
    ghost: SessionId,
    nonces: (u8, u8),
) -> (Pair, crate::envelope::Sealed) {
    let mut p = Pair::confirmed();
    let intro = p.parent_intro(ghost, nonces.0);
    p.t += 20_000;
    let r = p.baby_opens(&intro).unwrap().reply.unwrap();
    p.t += delay_ms;
    let answer = p.ghost_echo(ghost, Challenge(r.challenge), nonces.1);
    (p, answer)
}

#[test]
fn an_expired_challenge_is_refused() {
    let (mut p, answer) = answered_after(CHALLENGE_VALID_MS + 1, sid(0x7B), (60, 61));
    // The ghost answers 61 s later.
    assert_eq!(p.baby_opens(&answer), Err(OpenError::ChallengeExpired));
    assert_eq!(p.baby.peer_session(), Some(p.parent.own_session()));
}

#[test]
fn a_challenge_just_inside_its_validity_confirms() {
    let ghost = sid(0x7C);
    // `baby_opens` ticks the clock once more, so the delay stays one short of the limit.
    let (mut p, answer) = answered_after(CHALLENGE_VALID_MS - 1, ghost, (62, 63));
    assert!(p.baby_opens(&answer).unwrap().confirmed);
    assert_eq!(p.baby.peer_session(), Some(ghost));
}

#[test]
fn a_reused_or_foreign_challenge_is_refused() {
    let mut p = Pair::confirmed();
    let (a, b) = (sid(0x81), sid(0x82));
    p.t += 20_000;
    let ra = p.baby_opens(&p.parent_intro(a, 70)).unwrap().reply.unwrap();
    p.t += 6_000;
    let rb_ = p.baby_opens(&p.parent_intro(b, 71)).unwrap().reply.unwrap();
    // B echoes A's challenge: not open for B.
    let foreign = p.ghost_echo(b, Challenge(ra.challenge), 72);
    assert_eq!(p.baby_opens(&foreign), Err(OpenError::BadChallenge));
    // A uses its own challenge: promotes.
    let own = p.ghost_echo(a, Challenge(ra.challenge), 73);
    assert!(p.baby_opens(&own).unwrap().confirmed);
    // The consumed challenge presented by another session is refused.
    let consumed = Forged::here(Role::Parent, b, 75)
        .to(p.baby.own_session())
        .seq(Seq(3))
        .echo(Challenge(ra.challenge))
        .seal(&p.k);
    assert_eq!(p.baby_opens(&consumed), Err(OpenError::BadChallenge));
    // B's own challenge still works once, and then B is the confirmed session.
    let b_own = Forged::here(Role::Parent, b, 76)
        .to(p.baby.own_session())
        .seq(Seq(4))
        .echo(Challenge(rb_.challenge))
        .seal(&p.k);
    assert!(p.baby_opens(&b_own).unwrap().confirmed);
    assert!(p.baby.is_retired(&a));
    // An echo from a session never seen has no challenge to answer.
    let unseen = Forged::here(Role::Parent, sid(0x83), 78)
        .to(p.baby.own_session())
        .echo(Challenge(rb_.challenge))
        .seal(&p.k);
    assert_eq!(p.baby_opens(&unseen), Err(OpenError::BadChallenge));
}

#[test]
fn non_here_messages_must_not_carry_challenge_fields() {
    let mut p = Pair::confirmed();
    let s = p
        .baby_forges(MessageClass::Control, Seq(50), 80)
        .challenge(Challenge([1; 16]))
        .seal(&p.k);
    assert_eq!(p.parent_opens(&s), Err(OpenError::Malformed));
}

#[test]
fn candidate_replies_are_limited_to_one_challenge_per_five_seconds() {
    let mut p = Pair::confirmed();
    p.t = 100_000;
    assert!(
        p.baby_opens(&p.parent_intro(sid(0x20), 0x20))
            .unwrap()
            .reply
            .is_some()
    );
    assert!(
        p.baby_opens(&p.parent_intro(sid(0x21), 0x21))
            .unwrap()
            .reply
            .is_none()
    );
    p.t += 5_000;
    assert!(
        p.baby_opens(&p.parent_intro(sid(0x22), 0x22))
            .unwrap()
            .reply
            .is_some()
    );
}

#[test]
fn at_most_ten_replies_per_ten_minutes_with_a_confirmed_session() {
    let mut p = Pair::confirmed();
    p.t = 100_000;
    let mut answered = 0;
    for n in 0..30u8 {
        let s = p.parent_intro(sid(0x90 + n), 0x90 + n);
        p.t += CHALLENGE_MIN_INTERVAL_MS;
        if p.baby_opens(&s).unwrap().reply.is_some() {
            answered += 1;
        }
    }
    // 30 candidates over 150 s: only the budget limits them.
    assert!(answered <= REPLY_BUDGET, "{answered}");
    assert!(answered >= REPLY_BUDGET - 3, "{answered}");
    // After the window passes the budget is back.
    p.t += REPLY_BUDGET_WINDOW_MS;
    let s = p.parent_intro(sid(0xF0), 0xF0);
    assert!(p.baby_opens(&s).unwrap().reply.is_some());
}
