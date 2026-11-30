//! What the relay delivers to a raw client, and what it sends back.

use guardedsleep_core::envelope::MessageClass;
use guardedsleep_core::protocol::{
    Role, ServerMessage, SignalPayload, encode_hello, encode_signal, parse_server_message,
    parse_signal_payload, signal_payload_json,
};
use serde_json::Value;

use super::RawMode;
use crate::world::{ActorIx, ToClient, World};

fn class_of(p: &SignalPayload) -> MessageClass {
    match p {
        SignalPayload::Sdp { .. } => MessageClass::Description,
        SignalPayload::Ice { .. } | SignalPayload::IceBundle { .. } => MessageClass::Candidates,
        SignalPayload::RequestOffer { .. } | SignalPayload::StopNotice => MessageClass::Control,
    }
}

impl World {
    pub(crate) fn raw_on_signaling(&mut self, a: ActorIx, msg: ToClient) {
        match msg {
            ToClient::Opened => {
                let role = self.actors[a].role;
                let room = self.raw_room(a);
                self.client_send(a, encode_hello(role, &room), None);
            }
            ToClient::Closed => {}
            ToClient::Text(text) => {
                if let Some(m) = parse_server_message(&text) {
                    self.raw_on_server_message(a, m);
                }
            }
        }
    }

    fn raw_on_server_message(&mut self, a: ActorIx, m: ServerMessage) {
        match m {
            ServerMessage::Welcome { client_id, .. } => {
                let raw = self.raw_mut(a);
                raw.client_id = Some(client_id);
                if raw.mode == RawMode::ForgedOffer {
                    let after = raw.act_after_ms;
                    self.schedule_raw_act(a, after);
                }
            }
            ServerMessage::Members { peers } => {
                self.raw_mut(a).members =
                    peers.into_iter().map(|m| (m.client_id, m.role)).collect();
                self.raw_greet(a);
                self.raw_maybe_request(a);
            }
            ServerMessage::Signal { from, payload } => self.raw_on_payload(a, &from, &payload),
            _ => {}
        }
    }

    /// One inbound relay `signal`: a PSK holder opens the envelope (and answers the confirmation
    /// handshake); the outsider only understands plaintext.
    fn raw_on_payload(&mut self, a: ActorIx, from: &str, payload: &Value) {
        let now = self.now;
        if self.raw(a).peer.is_none() {
            if let Some(p) = parse_signal_payload(payload) {
                self.raw_on_signal(a, from, p);
            }
            return;
        }
        let opened = self
            .raw_mut(a)
            .peer
            .as_mut()
            .and_then(|p| p.accept(now, payload).ok());
        let Some((opened, reply)) = opened else {
            return;
        };
        if let Some(reply) = reply {
            let text = encode_signal(&self.raw_room(a), Some(from), reply);
            self.client_send(a, text, None);
        }
        if opened.class == MessageClass::Here {
            return;
        }
        let signal = serde_json::from_slice::<Value>(&opened.message)
            .ok()
            .and_then(|v| parse_signal_payload(&v));
        if let Some(p) = signal {
            self.raw_on_signal(a, from, p);
        }
    }

    /// A PSK holder announces itself to the baby once per baby socket.
    pub(super) fn raw_greet(&mut self, a: ActorIx) {
        let Some(baby) = self.raw_baby(a) else {
            return;
        };
        let room = self.raw_room(a);
        let raw = self.raw_mut(a);
        if raw.greeted.as_deref() == Some(baby.as_str()) {
            return;
        }
        let Some(peer) = raw.peer.as_mut() else {
            return;
        };
        let here = peer.here();
        raw.greeted = Some(baby.clone());
        let text = encode_signal(&room, Some(&baby), here);
        self.client_send(a, text, None);
    }

    /// Sends `payload` to `to`: sealed for a PSK holder (dropped while the baby has not confirmed
    /// it yet), plaintext for the outsider.
    pub(super) fn raw_send_signal(&mut self, a: ActorIx, to: &str, payload: &SignalPayload) {
        let room = self.raw_room(a);
        let json = signal_payload_json(payload);
        let wire = match self.raw_mut(a).peer.as_mut() {
            Some(peer) => match peer.try_say(class_of(payload), &json) {
                Some(sealed) => sealed,
                None => return,
            },
            None => json,
        };
        let text = encode_signal(&room, Some(to), wire);
        self.client_send(a, text, None);
    }

    /// The room member of that role other than this client.
    pub(super) fn raw_member(&self, a: ActorIx, role: Role) -> Option<String> {
        let raw = self.actors[a].raw.as_ref()?;
        raw.members
            .iter()
            .find(|(id, r)| *r == role && Some(id) != raw.client_id.as_ref())
            .map(|(id, _)| id.clone())
    }

    /// The room member this raw client talks to: the baby for the parent-side attackers, the
    /// parent for `PskStop`.
    pub(super) fn raw_baby(&self, a: ActorIx) -> Option<String> {
        let mode = self.actors[a].raw.as_ref()?.mode;
        let want = if mode == RawMode::PskStop {
            Role::Parent
        } else {
            Role::Baby
        };
        self.raw_member(a, want)
    }
}
