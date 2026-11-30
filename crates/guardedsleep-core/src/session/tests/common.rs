//! Shared builders of the session tests: configs, inputs and a baby and parent pair.

use crate::pairing::encode_psk;
use crate::protocol::{Role, SignalPayload, signal_payload_json};
use crate::session::build::session_aid;
use crate::session::{Action, Input, Session, SessionConfig, SessionEvent};

pub(super) const OFFER: &str = "v=0\r\na=fingerprint:sha-256 AA:AB:AC:AD:AE:AF:B0:B1:B2:B3:B4:B5:B6:B7:B8:B9:BA:BB:BC:BD:BE:BF:C0:C1:C2:C3:C4:C5:C6:C7:C8:C9\r\n";
pub(super) const ANSWER: &str = "v=0\r\na=fingerprint:sha-256 CC:CD:CE:CF:D0:D1:D2:D3:D4:D5:D6:D7:D8:D9:DA:DB:DC:DD:DE:DF:E0:E1:E2:E3:E4:E5:E6:E7:E8:E9:EA:EB\r\n";

pub(super) fn cfg(role: Role, psk: &[u8]) -> SessionConfig {
    let mut c = SessionConfig::with_defaults(role, "room-1".into(), Some(encode_psk(psk)));
    c.heartbeat_interval_ms = 5_000;
    c.heartbeat_stale_ms = 15_000;
    c.noise_hold_ms = 300;
    c
}

pub(super) fn data_texts(actions: &[Action]) -> Vec<String> {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::SendData { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

pub(super) fn has_event(actions: &[Action], pred: impl Fn(&SessionEvent) -> bool) -> bool {
    actions
        .iter()
        .any(|a| matches!(a, Action::Emit { event } if pred(event)))
}

/// The own attempt id of a session of `role` in the test room.
pub(super) fn aid_of(role: Role) -> String {
    session_aid(role, "room-1")
}

/// A relayed signal of `from` carrying `payload`.
pub(super) fn signal_from(from: &str, payload: &SignalPayload) -> Input {
    Input::SignalingMessage {
        text: serde_json::json!({
            "type": "signal",
            "from": from,
            "payload": signal_payload_json(payload),
        })
        .to_string(),
    }
}

pub(super) fn sdp_signal(from: &str, role: Role, sdp_type: &str, sdp: &str) -> Input {
    signal_from(
        from,
        &SignalPayload::Sdp {
            aid: aid_of(role),
            sdp_type: sdp_type.into(),
            sdp: sdp.into(),
            re: None,
        },
    )
}

pub(super) fn welcome(id: &str) -> Input {
    Input::SignalingMessage {
        text: format!(r#"{{"type":"welcome","clientId":"{id}","roomId":"room-1"}}"#),
    }
}

pub(super) fn peer(id: &str) -> Input {
    Input::SignalingMessage {
        text: format!(r#"{{"type":"peer","peerId":"{id}"}}"#),
    }
}

pub(super) fn local_description(sdp_type: &str, sdp: &str) -> Input {
    Input::LocalDescription {
        sdp_type: sdp_type.into(),
        sdp: sdp.into(),
    }
}

pub(super) fn data_message(text: String) -> Input {
    Input::DataChannelMessage { text }
}

/// Drives a baby and a parent session against each other with an in-memory relay.
pub(super) struct Pair {
    pub baby: Session,
    pub parent: Session,
}

impl Pair {
    /// Connects both sides through the whole handshake; returns the pair and what each emitted.
    pub(super) fn connect(baby_psk: &[u8], parent_psk: &[u8]) -> (Self, Vec<Action>, Vec<Action>) {
        let mut baby = Session::new(cfg(Role::Baby, baby_psk)).unwrap();
        let mut parent = Session::new(cfg(Role::Parent, parent_psk)).unwrap();
        baby.handle(0, Input::SignalingOpen);
        parent.handle(0, Input::SignalingOpen);
        baby.handle(0, welcome("b"));
        parent.handle(0, welcome("p"));
        let a = baby.handle(1, peer("p"));
        assert!(a.contains(&Action::CreateOffer));
        parent.handle(1, peer("b"));
        baby.handle(2, local_description("offer", OFFER));
        let a = parent.handle(3, sdp_signal("b", Role::Baby, "offer", OFFER));
        assert!(a.contains(&Action::CreateAnswer));
        parent.handle(4, local_description("answer", ANSWER));
        baby.handle(5, sdp_signal("p", Role::Parent, "answer", ANSWER));
        let mut bo = baby.handle(6, Input::DataChannelOpen);
        let mut po = parent.handle(6, Input::DataChannelOpen);
        let b_proof = data_texts(&bo);
        let p_proof = data_texts(&po);
        for t in p_proof {
            bo.extend(baby.handle(7, data_message(t)));
        }
        for t in b_proof {
            po.extend(parent.handle(7, data_message(t)));
        }
        (Self { baby, parent }, bo, po)
    }

    /// A pair with the same PSK on both sides.
    pub(super) fn verified() -> Self {
        Self::connect(&[5u8; 32], &[5u8; 32]).0
    }
}
