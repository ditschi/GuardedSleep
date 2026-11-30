//! The pairing proof through the session: who verifies and who fails.

use super::common::*;
use crate::attempt::SdpType;
use crate::protocol::Role;
use crate::session::{Action, Input, Session, SessionEvent};

#[test]
fn matching_psk_verifies_both_sides() {
    let (pair, bo, po) = Pair::connect(&PskFill::filled(9), &PskFill::filled(9));
    assert!(pair.baby.is_verified() && pair.parent.is_verified());
    assert!(has_event(&bo, |e| *e == SessionEvent::PairingVerified));
    assert!(has_event(&po, |e| *e == SessionEvent::PairingVerified));
}

#[test]
fn both_roles_send_a_heartbeat_immediately_after_verification() {
    let (_pair, bo, po) = Pair::connect(&PskFill::filled(9), &PskFill::filled(9));
    assert!(data_texts(&bo).iter().any(|t| t.contains("\"heartbeat\"")));
    assert!(data_texts(&po).iter().any(|t| t.contains("\"heartbeat\"")));
}

#[test]
fn wrong_psk_fails_both_sides() {
    let (pair, bo, po) = Pair::connect(&PskFill::filled(1), &PskFill::filled(2));
    assert!(!pair.baby.is_verified() && !pair.parent.is_verified());
    let mismatch = |e: &SessionEvent| matches!(e, SessionEvent::Failed { reason } if reason == "pair_proof_mismatch");
    assert!(has_event(&bo, mismatch));
    assert!(has_event(&po, mismatch));
    assert!(po.contains(&Action::CloseTransport));
}

#[test]
fn app_messages_before_verification_are_dropped() {
    let mut parent = Session::new(cfg(Role::Parent, &PskFill::filled(3))).unwrap();
    let a = parent.handle(
        0,
        data_message(r#"{"type":"noise_alert","v":3,"rms":0.9,"t":1}"#.into()),
    );
    assert!(a.is_empty());
}

#[test]
fn pairing_times_out_without_remote_proof() {
    let mut baby = Session::new(cfg(Role::Baby, &PskFill::filled(1))).unwrap();
    baby.handle(0, welcome(Role::Baby));
    baby.handle(0, peer(Role::Parent));
    baby.handle(0, local_description(SdpType::Offer, OFFER));
    baby.handle(0, sdp_signal(Role::Parent, SdpType::Answer, ANSWER));
    baby.handle(0, Input::DataChannelOpen);
    let a = baby.handle(15_000, Input::Tick);
    assert!(has_event(
        &a,
        |e| matches!(e, SessionEvent::Failed { reason } if reason == "attempt_timeout")
    ));
}
