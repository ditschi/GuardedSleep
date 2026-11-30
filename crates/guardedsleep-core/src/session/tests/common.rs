//! Shared builders of the session tests: configs, inputs and a baby and parent pair.

use crate::pairing::encode_psk;
use crate::protocol::{Role, SignalPayload, signal_payload_json};
use crate::session::build::session_aid;
use crate::session::{Action, Input, Session, SessionConfig, SessionEvent};

pub(super) const OFFER: &str = "v=0\r\na=fingerprint:sha-256 AA:AB:AC:AD:AE:AF:B0:B1:B2:B3:B4:B5:B6:B7:B8:B9:BA:BB:BC:BD:BE:BF:C0:C1:C2:C3:C4:C5:C6:C7:C8:C9\r\n";
pub(super) const ANSWER: &str = "v=0\r\na=fingerprint:sha-256 CC:CD:CE:CF:D0:D1:D2:D3:D4:D5:D6:D7:D8:D9:DA:DB:DC:DD:DE:DF:E0:E1:E2:E3:E4:E5:E6:E7:E8:E9:EA:EB\r\n";

/// A pairing key of 32 equal bytes: two sides with the same fill share the PSK, two different fills
/// do not.
pub(super) struct Psk(u8);

impl Psk {
    pub(super) fn filled(byte: u8) -> Self {
        Self(byte)
    }

    fn encoded(&self) -> String {
        encode_psk(&[self.0; 32])
    }
}

/// The kind of a session description in a signal.
#[derive(Clone, Copy)]
pub(super) enum SdpKind {
    Offer,
    Answer,
}

impl SdpKind {
    fn as_str(self) -> &'static str {
        match self {
            SdpKind::Offer => "offer",
            SdpKind::Answer => "answer",
        }
    }
}

/// The relay client id the tests give a device of `role`.
fn client_id(role: Role) -> &'static str {
    match role {
        Role::Baby => "b",
        Role::Parent => "p",
    }
}

pub(super) fn cfg(role: Role, psk: &Psk) -> SessionConfig {
    let mut c = SessionConfig::with_defaults(role, "room-1".into(), Some(psk.encoded()));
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

/// A relayed signal of the device `from` carrying `payload`.
pub(super) fn signal_from(from: Role, payload: &SignalPayload) -> Input {
    Input::SignalingMessage {
        text: serde_json::json!({
            "type": "signal",
            "from": client_id(from),
            "payload": signal_payload_json(payload),
        })
        .to_string(),
    }
}

/// The description `sdp` of the attempt of `from`, relayed to the other side.
pub(super) fn sdp_signal(from: Role, kind: SdpKind, sdp: &str) -> Input {
    signal_from(
        from,
        &SignalPayload::Sdp {
            aid: aid_of(from),
            sdp_type: kind.as_str().into(),
            sdp: sdp.into(),
            re: None,
        },
    )
}

/// The relay's `welcome` to the device of `role`.
pub(super) fn welcome(role: Role) -> Input {
    let id = client_id(role);
    Input::SignalingMessage {
        text: format!(r#"{{"type":"welcome","clientId":"{id}","roomId":"room-1"}}"#),
    }
}

/// The relay's note that the device of `role` is in the room.
pub(super) fn peer(role: Role) -> Input {
    let id = client_id(role);
    Input::SignalingMessage {
        text: format!(r#"{{"type":"peer","peerId":"{id}"}}"#),
    }
}

pub(super) fn local_description(kind: SdpKind, sdp: &str) -> Input {
    Input::LocalDescription {
        sdp_type: kind.as_str().into(),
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
    pub(super) fn connect(baby_psk: &Psk, parent_psk: &Psk) -> (Self, Vec<Action>, Vec<Action>) {
        let mut baby = Session::new(cfg(Role::Baby, baby_psk)).unwrap();
        let mut parent = Session::new(cfg(Role::Parent, parent_psk)).unwrap();
        baby.handle(0, Input::SignalingOpen);
        parent.handle(0, Input::SignalingOpen);
        baby.handle(0, welcome(Role::Baby));
        parent.handle(0, welcome(Role::Parent));
        let a = baby.handle(1, peer(Role::Parent));
        assert!(a.contains(&Action::CreateOffer));
        parent.handle(1, peer(Role::Baby));
        baby.handle(2, local_description(SdpKind::Offer, OFFER));
        let a = parent.handle(3, sdp_signal(Role::Baby, SdpKind::Offer, OFFER));
        assert!(a.contains(&Action::CreateAnswer));
        parent.handle(4, local_description(SdpKind::Answer, ANSWER));
        baby.handle(5, sdp_signal(Role::Parent, SdpKind::Answer, ANSWER));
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
        Self::connect(&Psk::filled(5), &Psk::filled(5)).0
    }
}
