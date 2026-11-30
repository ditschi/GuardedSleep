//! Signal payloads and the peer joining and leaving.

use super::common::*;
use crate::attempt::SdpType;
use crate::protocol::{IceCandidate, Role, SignalPayload};
use crate::session::{Action, Input, Session, SessionEvent};

fn ice_from_baby(aid: &str) -> Input {
    signal_from(
        Role::Baby,
        &SignalPayload::Ice {
            aid: aid.into(),
            candidate: IceCandidate {
                candidate: "candidate:1".into(),
                sdp_mid: None,
                sdp_m_line_index: None,
            },
        },
    )
}

#[test]
fn once_verified_even_a_candidate_with_the_right_aid_is_ignored() {
    let mut pair = Pair::verified();
    let own = aid_of(Role::Baby);
    assert!(pair.parent.handle(8, ice_from_baby(&own)).is_empty());
    assert!(
        pair.parent
            .handle(8, ice_from_baby(&"c".repeat(32)))
            .is_empty()
    );
}

#[test]
fn during_negotiation_only_candidates_with_the_peers_aid_pass() {
    let mut parent = Session::new(cfg(Role::Parent, &PskFill::filled(5))).unwrap();
    parent.handle(0, Input::SignalingOpen);
    parent.handle(0, welcome(Role::Parent));
    parent.handle(1, peer(Role::Baby));
    parent.handle(3, sdp_signal(Role::Baby, SdpType::Offer, OFFER));
    let own = aid_of(Role::Baby);
    assert!(matches!(
        parent.handle(4, ice_from_baby(&own)).as_slice(),
        [Action::AddIceCandidate { .. }]
    ));
    assert!(parent.handle(4, ice_from_baby(&"c".repeat(32))).is_empty());
}

#[test]
fn peer_leaving_raises_link_lost_immediately() {
    let mut pair = Pair::verified();
    let a = pair.parent.handle(
        100,
        Input::SignalingMessage {
            text: r#"{"type":"peer","peerId":null}"#.into(),
        },
    );
    assert!(has_event(
        &a,
        |e| matches!(e, SessionEvent::LinkLost { reason } if reason == "peer_left")
    ));
}
