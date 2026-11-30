//! The attacks themselves: the stop notice of a PSK holder, the pairing proof of the wrong PSK, the
//! reflection and the forged traffic of the outsider.

use guardedsleep_core::envelope::MessageClass;
use guardedsleep_core::pairing::{PairProofBinding, pair_proof_mac_v3};
use guardedsleep_core::protocol::{
    DataMessage, IceCandidate, Role, SignalPayload, encode_data_message, encode_signal,
    parse_data_message, signal_payload_json,
};
use guardedsleep_core::testing::colon_fingerprint;

use super::RawMode;
use crate::world::{ActorIx, PcHandle, World};

impl World {
    /// `PskStop`: once it has seen the parent's session, a stop notice sealed to it (the parent never
    /// echoes the attacker's challenge, so it is not confirmed).
    pub(super) fn raw_psk_stop(&mut self, a: ActorIx) {
        let Some(parent) = self.raw_baby(a) else {
            return;
        };
        let room = self.raw_room(a);
        let raw = self.raw_mut(a);
        if raw.mode != RawMode::PskStop || raw.acted {
            return;
        }
        let json = signal_payload_json(&SignalPayload::StopNotice);
        let Some(sealed) = raw
            .peer
            .as_mut()
            .and_then(|p| p.say_unconfirmed(MessageClass::Control, &json))
        else {
            return;
        };
        raw.acted = true;
        let text = encode_signal(&room, Some(&parent), sealed);
        self.client_send(a, text, None);
    }

    /// `WrongPsk`: when the DataChannel opens, a pairing proof made with the other PSK.
    pub(crate) fn raw_on_open(&mut self, a: ActorIx, h: PcHandle) {
        let raw = self.raw(a);
        if raw.mode != RawMode::WrongPsk {
            return;
        }
        let (Some(baby_fp), room, psk) = (raw.baby_fp.clone(), raw.room.clone(), raw.psk.clone())
        else {
            return;
        };
        let my_fp = self.actors[a].pcs[&h.raw()].fp.clone();
        let binding = PairProofBinding {
            sender_role: Role::Parent,
            room_id: &room,
            fp_sender: &my_fp,
            fp_receiver: &baby_fp,
        };
        if let Some(mac) = pair_proof_mac_v3(&psk, &binding) {
            self.send_data(a, h, encode_data_message(&DataMessage::PairProof { mac }));
        }
    }

    /// `Reflect`: the baby's own proof goes back to it.
    pub(crate) fn raw_on_data(&mut self, a: ActorIx, h: PcHandle, text: &str) {
        let proof = matches!(
            parse_data_message(text),
            Some(DataMessage::PairProof { .. })
        );
        if self.raw(a).mode == RawMode::Reflect && proof {
            self.send_data(a, h, text.to_owned());
        }
    }

    /// Forged traffic towards a verified pair: new-aid offer, candidate, `request_offer` and
    /// `stop_notice`, optionally with a `from` forged by a compromised relay.
    pub(crate) fn raw_act(&mut self, a: ActorIx) {
        let raw = self.raw_mut(a);
        if raw.acted {
            return;
        }
        raw.acted = true;
        let (room, spoof) = (raw.room.clone(), raw.spoof);
        let (Some(baby), Some(parent)) = (
            self.raw_member(a, Role::Baby),
            self.raw_member(a, Role::Parent),
        ) else {
            return;
        };
        let fp = self.fresh_fp();
        let forged_offer = SignalPayload::Sdp {
            aid: self.rng.aid(),
            sdp_type: "offer".into(),
            sdp: format!(
                "v=0\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=sendonly\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=recvonly\r\na=fingerprint:sha-256 {}\r\n",
                colon_fingerprint(&fp)
            ),
            re: None,
        };
        let forged_ice = SignalPayload::Ice {
            aid: self.rng.aid(),
            candidate: IceCandidate {
                candidate: "forged".into(),
                sdp_mid: Some("0".into()),
                sdp_m_line_index: Some(0),
            },
        };
        let request = SignalPayload::RequestOffer {
            aid: self.rng.aid(),
        };
        // Without the PSK the stranger cannot seal anything: a bare stop is plaintext noise.
        let bare_stop = SignalPayload::StopNotice;
        let to_parent = [forged_offer, forged_ice, bare_stop.clone()];
        let to_baby = [request, bare_stop];
        for p in to_parent {
            let text = encode_signal(&room, Some(&parent), signal_payload_json(&p));
            self.client_send(a, text, spoof.then(|| baby.clone()));
        }
        for p in to_baby {
            let text = encode_signal(&room, Some(&baby), signal_payload_json(&p));
            self.client_send(a, text, spoof.then(|| parent.clone()));
        }
    }
}
