//! Session rules: recipients, senders, retired and candidate sessions.

use super::common::{Forged, Pair, sid};
use crate::envelope::units::{Nonce, Seq};
use crate::envelope::{MessageClass, OpenError, Outbound, SessionId};
use crate::protocol::Role;

#[test]
fn a_resealed_copy_with_a_new_id_but_an_old_seq_is_rejected() {
    let mut p = Pair::confirmed();
    let a = p.baby_sends(MessageClass::Control, b"x");
    let seq = p.parent_opens(&a).unwrap().seq;
    let again = p.baby_forges(MessageClass::Control, Seq(seq), 9).seal(&p.k);
    assert_eq!(p.parent_opens(&again), Err(OpenError::ReplayedSeq));
}

#[test]
fn a_here_from_the_confirmed_session_is_checked_for_seq_too() {
    let mut p = Pair::confirmed();
    let h = p
        .baby
        .seal(
            &p.k,
            &mut p.rb,
            &Outbound::new(MessageClass::Here, SessionId::NONE, b"again"),
        )
        .unwrap();
    assert!(p.parent_opens(&h).is_ok());
    let seq = p.baby.next_seq.unwrap() - 1;
    let stale = Forged::here(Role::Baby, p.baby.own_session(), 10)
        .seq(Seq(seq))
        .seal(&p.k);
    assert_eq!(p.parent_opens(&stale), Err(OpenError::ReplayedSeq));
}

#[test]
fn the_wrong_recipient_session_is_rejected() {
    let mut p = Pair::confirmed();
    let s = p
        .baby
        .seal(
            &p.k,
            &mut p.rb,
            &Outbound::new(MessageClass::Control, sid(0x55), b"x"),
        )
        .unwrap();
    assert_eq!(p.parent_opens(&s), Err(OpenError::WrongRecipient));
    assert!(!p.parent.replay.contains(&Nonce(s.id)));
    // A `here` naming a session that is not ours is refused as well.
    let h = p
        .baby
        .seal(
            &p.k,
            &mut p.rb,
            &Outbound::new(MessageClass::Here, sid(0x56), b"x"),
        )
        .unwrap();
    assert_eq!(p.parent_opens(&h), Err(OpenError::WrongRecipient));
}

#[test]
fn the_wrong_sender_session_is_rejected() {
    let mut p = Pair::confirmed();
    let s = Forged::new(Role::Baby, MessageClass::Control, sid(0x66), 1)
        .to(p.parent.own_session())
        .seal(&p.k);
    assert_eq!(p.parent_opens(&s), Err(OpenError::WrongSender));
}

#[test]
fn a_stored_stop_from_a_retired_sender_session_is_rejected() {
    let mut p = Pair::confirmed();
    let stop = p.baby_sends(MessageClass::Control, b"{\"type\":\"stop\"}");
    let old_baby = p.baby.own_session();
    assert!(p.parent_opens(&stop).is_ok());
    p.parent.retire(old_baby);
    assert!(p.parent.is_retired(&old_baby));
    assert_eq!(p.parent.peer_session(), None);
    p.restart_baby();
    let stored = Forged::new(Role::Baby, MessageClass::Control, old_baby, 3)
        .to(p.parent.own_session())
        .seq(Seq(7))
        .seal(&p.k);
    assert_eq!(p.parent_opens(&stored), Err(OpenError::RetiredSender));
    let old_here = Forged::here(Role::Baby, old_baby, 4).seal(&p.k);
    assert_eq!(p.parent_opens(&old_here), Err(OpenError::RetiredSender));
}

#[test]
fn a_stored_candidate_stop_never_promotes() {
    let mut p = Pair::confirmed();
    // A baby session that announced itself but never answered a challenge.
    let ghost = sid(0x77);
    let here = Forged::here(Role::Baby, ghost, 20).seal(&p.k);
    let o = p.parent_opens(&here).unwrap();
    assert!(!o.confirmed);
    // Its stored stop names our session, but only a challenge can promote.
    let stop = Forged::new(Role::Baby, MessageClass::Control, ghost, 21)
        .to(p.parent.own_session())
        .seq(Seq(1))
        .seal(&p.k);
    assert_eq!(p.parent_opens(&stop), Err(OpenError::WrongSender));
    assert_eq!(p.parent.peer_session(), Some(p.baby.own_session()));
}

#[test]
fn a_here_naming_our_session_is_only_a_candidate() {
    let mut p = Pair::confirmed();
    let here = Forged::here(Role::Baby, sid(0x78), 22)
        .to(p.parent.own_session())
        .seal(&p.k);
    let o = p.parent_opens(&here).unwrap();
    assert!(!o.confirmed);
    assert_eq!(p.parent.peer_session(), Some(p.baby.own_session()));
}

#[test]
fn a_delayed_here_from_a_superseded_session_does_not_displace_the_newer_one() {
    let mut p = Pair::confirmed();
    let old = p.restart_baby();
    let newer = p.baby.own_session();
    assert_eq!(p.parent.peer_session(), Some(newer));
    // The relay now delivers the first session's last `here`, naming our current session.
    let delayed = Forged::here(Role::Baby, old, 30)
        .to(p.parent.own_session())
        .seq(Seq(99))
        .seal(&p.k);
    assert_eq!(p.parent_opens(&delayed), Err(OpenError::RetiredSender));
    assert_eq!(p.parent.peer_session(), Some(newer));
}

#[test]
fn seventeen_restarts_then_a_replayed_first_here_does_not_promote() {
    let mut p = Pair::confirmed();
    let first = p.baby.own_session();
    for _ in 0..17 {
        p.restart_baby();
    }
    let current = p.baby.own_session();
    assert!(p.parent.is_retired(&first));
    let replay = Forged::here(Role::Baby, first, 31)
        .to(p.parent.own_session())
        .seq(Seq(5))
        .seal(&p.k);
    assert_eq!(p.parent_opens(&replay), Err(OpenError::RetiredSender));
    assert_eq!(p.parent.peer_session(), Some(current));
}

#[test]
fn a_new_confirmation_replaces_and_retires_the_previous_session() {
    let mut p = Pair::confirmed();
    let old = p.restart_baby();
    assert!(p.parent.is_retired(&old));
    assert_eq!(p.parent.peer_session(), Some(p.baby.own_session()));
}
