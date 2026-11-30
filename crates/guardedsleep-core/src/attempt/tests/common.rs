//! Shared builders of the attempt tests: SDPs, configs and wired-up attempt pairs.

use crate::attempt::{Attempt, AttemptConfig, AttemptEvent, Description, PeerDescription};
use crate::protocol::{DataMessage, Role, encode_data_message};
use crate::testing::colon_fingerprint;
use crate::time::{DurationMs, MonoMs};

pub(super) const PSK: [u8; 32] = [9u8; 32];
pub(super) const BABY_AID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
pub(super) const PARENT_AID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
/// An audio m-line.
pub(super) const M: &str = "m=audio 9 UDP/TLS/RTP/SAVPF 111\r\n";

/// A 32-byte fingerprint as the core normalizes it: lowercase hex.
pub(super) fn fph(seed: u8) -> String {
    (0..32u8)
        .map(|i| format!("{:02x}", seed.wrapping_add(i)))
        .collect()
}

/// The same fingerprint in the colon-separated upper-case form of an SDP.
pub(super) fn fpc(seed: u8) -> String {
    colon_fingerprint(&fph(seed))
}

/// A point on the monotonic clock.
pub(super) fn at(ms: u64) -> MonoMs {
    MonoMs::new(ms)
}

/// A description of a known type.
pub(super) fn desc<'a>(sdp_type: &str, sdp: &'a str) -> Description<'a> {
    Description::parse(sdp_type, sdp).expect("a known description type")
}

/// A description of a known type that came from the peer attempt `aid`.
pub(super) fn peer<'a>(aid: &'a str, sdp_type: &str, sdp: &'a str) -> PeerDescription<'a> {
    PeerDescription {
        aid,
        description: desc(sdp_type, sdp),
    }
}

/// The baby's offer: monitoring line `sendonly`, talk line `recvonly`.
pub(super) fn offer_sdp(fp: &str) -> String {
    two_lines("sendonly", "recvonly", fp)
}

/// The parent's answer: monitoring line `recvonly`, talk line `sendonly`.
pub(super) fn answer_sdp(fp: &str) -> String {
    two_lines("recvonly", "sendonly", fp)
}

/// Two audio m-lines with the given directions, then a fingerprint.
pub(super) fn two_lines(monitor: &str, talk: &str, fp: &str) -> String {
    format!("v=0\r\n{M}a={monitor}\r\n{M}a={talk}\r\na=fingerprint:sha-256 {fp}\r\n")
}

pub(super) fn cfg(role: Role, psk: &[u8]) -> AttemptConfig {
    AttemptConfig {
        role,
        psk: Some(psk.to_vec()),
        room: "room".into(),
        handle: 1,
        own_aid: match role {
            Role::Baby => BABY_AID.into(),
            Role::Parent => PARENT_AID.into(),
        },
        remote_aid: None,
        reply_to: None,
        heartbeat_interval: DurationMs::new(5_000),
        liveness: DurationMs::new(15_000),
        attempt_timeout: DurationMs::new(20_000),
        check_audio_directions: true,
        require_dtls_fingerprint: false,
    }
}

pub(super) fn dtls_cfg(role: Role) -> AttemptConfig {
    AttemptConfig {
        require_dtls_fingerprint: true,
        ..cfg(role, &PSK)
    }
}

pub(super) fn texts(ev: &[AttemptEvent]) -> Vec<String> {
    ev.iter()
        .filter_map(|e| match e {
            AttemptEvent::SendData(t) => Some(t.clone()),
            _ => None,
        })
        .collect()
}

pub(super) fn proof_text(mac: &str) -> String {
    encode_data_message(&DataMessage::PairProof { mac: mac.into() })
}

/// Whether the events carry a heartbeat to send.
pub(super) fn sends_heartbeat(ev: &[AttemptEvent]) -> bool {
    texts(ev).iter().any(|t| t.contains("\"heartbeat\""))
}

/// A baby and a parent attempt with an open DataChannel, and the proof each sent.
pub(super) struct OpenPair {
    pub baby: Attempt,
    pub parent: Attempt,
    pub baby_proof: String,
    pub parent_proof: String,
}

/// A baby that offered and a parent that took the offer and answered; the baby has not read
/// the answer yet.
pub(super) fn offered_pair(
    baby_cfg: AttemptConfig,
    parent_cfg: AttemptConfig,
) -> (Attempt, Attempt) {
    let mut baby = Attempt::new(baby_cfg, at(0));
    let mut parent = Attempt::new(parent_cfg, at(0));
    baby.on_local_description(at(1), desc("offer", &offer_sdp(&fpc(0xaa))));
    parent
        .on_remote_description(at(2), peer(BABY_AID, "offer", &offer_sdp(&fpc(0xaa))))
        .unwrap();
    parent.on_local_description(at(3), desc("answer", &answer_sdp(&fpc(0xcc))));
    (baby, parent)
}

/// Wires two attempts up to an open DataChannel with the standard SDPs.
pub(super) fn open_wired(baby_cfg: AttemptConfig, parent_cfg: AttemptConfig) -> OpenPair {
    let (mut baby, mut parent) = offered_pair(baby_cfg, parent_cfg);
    baby.on_remote_description(at(4), peer(PARENT_AID, "answer", &answer_sdp(&fpc(0xcc))))
        .unwrap();
    let baby_proof = texts(&baby.on_data_open(at(5))).pop().unwrap();
    let parent_proof = texts(&parent.on_data_open(at(5))).pop().unwrap();
    OpenPair {
        baby,
        parent,
        baby_proof,
        parent_proof,
    }
}

/// Wires a baby and a parent up to an open DataChannel; the proofs are not delivered yet.
pub(super) fn open_pair(baby_psk: &[u8], parent_psk: &[u8]) -> OpenPair {
    open_wired(cfg(Role::Baby, baby_psk), cfg(Role::Parent, parent_psk))
}

/// Both sides with `require_dtls_fingerprint`, DataChannel open and proofs sent.
pub(super) fn open_dtls_pair() -> OpenPair {
    open_wired(dtls_cfg(Role::Baby), dtls_cfg(Role::Parent))
}

/// A pair that exchanged its proofs at t = 6 and is verified (the PSKs match).
pub(super) fn verified_pair() -> (Attempt, Attempt) {
    let OpenPair {
        mut baby,
        mut parent,
        baby_proof,
        parent_proof,
    } = open_pair(&PSK, &PSK);
    parent.on_data_message(at(6), &baby_proof);
    baby.on_data_message(at(6), &parent_proof);
    (baby, parent)
}
