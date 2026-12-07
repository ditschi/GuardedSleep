//! The signaling side: the relay's messages, the peer's signal payloads and our own signals.

use serde_json::Value;

use super::output::emit_state;
use super::{Action, Session, SessionState};
use crate::attempt::{Description, PeerDescription};
use crate::protocol::{
    IceCandidate, Role, ServerMessage, SignalPayload, encode_signal, parse_server_message,
    parse_signal_payload, signal_payload_json,
};

/// The description a peer signalled and the attempt it belongs to.
struct RemoteDescription {
    aid: String,
    sdp_type: String,
    sdp: String,
}

impl Session {
    pub(super) fn on_server_message(&mut self, text: &str, out: &mut Vec<Action>) {
        let Some(msg) = parse_server_message(text) else {
            return;
        };
        match msg {
            ServerMessage::Welcome { room_id, .. } => self.on_welcome(room_id.as_deref(), out),
            ServerMessage::Peer { peer_id: Some(id) } => self.on_peer(id, out),
            ServerMessage::Peer { peer_id: None } => self.on_peer_left(out),
            ServerMessage::Signal { payload, .. } => self.on_signal(&payload, out),
            ServerMessage::Error { code, .. } => self.fail(&format!("signaling_error:{code}"), out),
            ServerMessage::Members { .. } | ServerMessage::IceServers(_) | ServerMessage::Pong => {}
        }
    }

    fn on_welcome(&mut self, room_id: Option<&str>, out: &mut Vec<Action>) {
        if room_id == Some(self.cfg.room_id.as_str()) {
            self.signaling.joined = true;
            emit_state(out, SessionState::Joined);
        }
    }

    /// The first peer is ours; the baby offers to it.
    fn on_peer(&mut self, id: String, out: &mut Vec<Action>) {
        if self.signaling.remote_peer.is_some() {
            return;
        }
        self.signaling.remote_peer = Some(id);
        if self.cfg.role == Role::Baby {
            out.push(Action::CreateOffer);
        }
    }

    fn on_peer_left(&mut self, out: &mut Vec<Action>) {
        if self.attempt.is_verified() {
            self.link_lost("peer_left", out);
        }
    }

    fn on_signal(&mut self, payload: &Value, out: &mut Vec<Action>) {
        let Some(p) = parse_signal_payload(payload) else {
            return;
        };
        match p {
            SignalPayload::Sdp {
                aid, sdp_type, sdp, ..
            } => self.on_remote_description(RemoteDescription { aid, sdp_type, sdp }, out),
            SignalPayload::Ice { aid, candidate } => self.on_remote_ice(&aid, vec![candidate], out),
            SignalPayload::IceBundle { aid, candidates } => {
                self.on_remote_ice(&aid, candidates, out)
            }
            SignalPayload::RequestOffer { .. } | SignalPayload::StopNotice => {}
        }
    }

    fn on_remote_description(&mut self, description: RemoteDescription, out: &mut Vec<Action>) {
        let Some(parsed) = Description::parse(&description.sdp_type, &description.sdp) else {
            return;
        };
        let peer = PeerDescription {
            aid: &description.aid,
            description: parsed,
        };
        let Some(events) = self.attempt.on_remote_description(self.now, peer) else {
            return;
        };
        out.push(Action::SetRemoteDescription {
            sdp_type: description.sdp_type,
            sdp: description.sdp,
        });
        if self.cfg.role == Role::Parent {
            out.push(Action::CreateAnswer);
        }
        self.apply(events, out);
    }

    /// Candidates of the attempt's remote side go to the platform; any other is dropped.
    fn on_remote_ice(&mut self, aid: &str, candidates: Vec<IceCandidate>, out: &mut Vec<Action>) {
        if !self.attempt.accepts_ice(aid) {
            return;
        }
        out.extend(
            candidates
                .into_iter()
                .map(|candidate| Action::AddIceCandidate { candidate }),
        );
    }

    pub(super) fn send_signal(&self, payload: SignalPayload, out: &mut Vec<Action>) {
        // Same rule as ws-client.ts: nothing is relayed before `welcome`.
        if !self.signaling.joined {
            return;
        }
        let text = encode_signal(
            &self.cfg.room_id,
            self.signaling.remote_peer.as_deref(),
            signal_payload_json(&payload),
        );
        out.push(Action::SendSignaling { text });
    }
}
