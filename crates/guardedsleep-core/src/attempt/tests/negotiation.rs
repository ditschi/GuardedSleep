//! The SDP and ICE entry points: what is accepted, rejected and signalled.

use super::common::*;
use crate::attempt::{Attempt, AttemptEvent, Description, PeerDescription};
use crate::protocol::{IceCandidate, Role, SignalPayload};

const STRANGER_AID: &str = "cccccccccccccccccccccccccccccccc";

/// A parent that has not seen a description yet, and the baby's offer.
fn parent_and_offer() -> (Attempt, Sdp) {
    (
        Attempt::new(cfg(Role::Parent), at(0)),
        offer_sdp(&fpc(0xaa)),
    )
}

#[test]
fn remote_description_filters_type_and_aid() {
    let (mut parent, s) = parent_and_offer();
    for (aid, sdp_type) in [
        (BABY_AID, "answer"),
        (PARENT_AID, "offer"),
        (BABY_AID, "bogus"),
    ] {
        let taken = Description::parse(sdp_type, &s).and_then(|description| {
            parent.on_remote_description(at(0), PeerDescription { aid, description })
        });
        assert!(taken.is_none(), "{aid} {sdp_type}");
    }
}

#[test]
fn only_one_remote_description_is_accepted() {
    let (mut parent, s) = parent_and_offer();
    let mut take = || {
        parent
            .on_remote_description(at(0), peer(BABY_AID, SdpType::Offer, &s))
            .is_some()
    };
    assert!(take());
    assert!(!take());
    assert_eq!(parent.remote_aid(), Some(BABY_AID));
}

#[test]
fn an_agreed_remote_aid_rejects_any_other_description() {
    let mut c = cfg(Role::Baby);
    c.remote_aid = Some(PARENT_AID.into());
    let mut baby = Attempt::new(c, at(0));
    let s = answer_sdp(&fpc(0xcc));
    assert!(
        baby.on_remote_description(at(0), peer(STRANGER_AID, SdpType::Answer, &s))
            .is_none()
    );
    assert!(
        baby.on_remote_description(at(0), peer(PARENT_AID, SdpType::Answer, &s))
            .is_some()
    );
}

#[test]
fn ice_is_filtered_by_remote_aid() {
    let mut parent = Attempt::new(cfg(Role::Parent), at(0));
    assert!(!parent.accepts_ice(BABY_AID));
    parent
        .on_remote_description(
            at(0),
            peer(BABY_AID, SdpType::Offer, &offer_sdp(&fpc(0xaa))),
        )
        .unwrap();
    assert!(parent.accepts_ice(BABY_AID));
    assert!(!parent.accepts_ice(STRANGER_AID));
}

#[test]
fn ice_is_ignored_once_the_attempt_is_verified() {
    let OpenPair {
        mut baby,
        mut parent,
        baby_proof,
        parent_proof,
    } = open_pair();
    assert!(parent.accepts_ice(BABY_AID));
    parent.on_data_message(at(6), &baby_proof);
    baby.on_data_message(at(6), &parent_proof);
    assert!(parent.is_verified());
    assert!(!parent.accepts_ice(BABY_AID));
    assert!(!baby.accepts_ice(PARENT_AID));
}

#[test]
fn local_sdp_is_signalled_with_own_aid_once() {
    let mut baby = Attempt::new(cfg(Role::Baby), at(0));
    let ev = baby.on_local_description(at(0), desc(SdpType::Offer, &offer_sdp(&fpc(0xaa))));
    assert!(matches!(
        ev.as_slice(),
        [AttemptEvent::Signal(SignalPayload::Sdp { aid, .. })] if aid == BABY_AID
    ));
    assert!(
        baby.on_local_description(at(0), desc(SdpType::Offer, &offer_sdp(&fpc(0xaa))))
            .is_empty()
    );
}

#[test]
fn local_ice_is_signalled_with_own_aid() {
    let mut baby = Attempt::new(cfg(Role::Baby), at(0));
    let ice = baby.on_local_ice(IceCandidate {
        candidate: "c".into(),
        sdp_mid: None,
        sdp_m_line_index: None,
    });
    assert!(matches!(
        ice.as_slice(),
        [AttemptEvent::Signal(SignalPayload::Ice { aid, .. })] if aid == BABY_AID
    ));
}
