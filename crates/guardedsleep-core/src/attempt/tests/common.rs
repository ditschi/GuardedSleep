//! Shared builders of the attempt tests: SDPs, configs and wired-up attempt pairs.

use crate::attempt::audio_scan::Dir;
pub(super) use crate::attempt::description::SdpType;
use crate::attempt::{Attempt, AttemptConfig, AttemptEvent, Description, PeerDescription};
use crate::pairing::{PairProofBinding, pair_proof_mac_v3};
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

/// A fingerprint in the upper-case colon form of an SDP (`AB:CD:...`), as `fpc` makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SdpFingerprint(String);

impl std::ops::Deref for SdpFingerprint {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for SdpFingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The same fingerprint as `fph(seed)` in the form of an SDP.
pub(super) fn fpc(seed: u8) -> SdpFingerprint {
    SdpFingerprint(colon_fingerprint(&fph(seed)))
}

/// The proof the parent (certificate `0xcc`) sends a baby that offered with certificate `0xaa`.
pub(super) fn parent_proof_for_cc_and_aa() -> String {
    let binding = PairProofBinding {
        sender_role: Role::Parent,
        room_id: "room",
        fp_sender: &fph(0xcc),
        fp_receiver: &fph(0xaa),
    };
    pair_proof_mac_v3(&PSK, &binding).unwrap()
}

/// The text of a session description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Sdp(pub(super) String);

impl std::ops::Deref for Sdp {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Sdp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A point on the monotonic clock.
pub(super) fn at(ms: u64) -> MonoMs {
    MonoMs::new(ms)
}

/// A description of the given kind.
pub(super) fn desc<'a>(kind: SdpType, sdp: &'a Sdp) -> Description<'a> {
    Description { kind, sdp }
}

/// A description that came from the peer attempt `aid`.
pub(super) fn peer<'a>(aid: &'a str, kind: SdpType, sdp: &'a Sdp) -> PeerDescription<'a> {
    PeerDescription {
        aid,
        description: desc(kind, sdp),
    }
}

/// The baby's offer: monitoring line `sendonly`, talk line `recvonly`.
pub(super) fn offer_sdp(fp: &SdpFingerprint) -> Sdp {
    two_lines(Dir::SendOnly, Dir::RecvOnly, fp)
}

/// The parent's answer: monitoring line `recvonly`, talk line `sendonly`.
pub(super) fn answer_sdp(fp: &SdpFingerprint) -> Sdp {
    two_lines(Dir::RecvOnly, Dir::SendOnly, fp)
}

pub(super) fn attribute(dir: Dir) -> &'static str {
    match dir {
        Dir::SendOnly => "sendonly",
        Dir::RecvOnly => "recvonly",
        Dir::SendRecv => "sendrecv",
        Dir::Inactive => "inactive",
    }
}

/// Two audio m-lines with the given directions, then a fingerprint.
pub(super) fn two_lines(monitor: Dir, talk: Dir, fp: &SdpFingerprint) -> Sdp {
    let (monitor, talk) = (attribute(monitor), attribute(talk));
    Sdp(format!(
        "v=0\r\n{M}a={monitor}\r\n{M}a={talk}\r\na=fingerprint:sha-256 {fp}\r\n"
    ))
}

pub(super) fn cfg(role: Role) -> AttemptConfig {
    AttemptConfig {
        role,
        psk: Some(PSK.to_vec()),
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
        ..cfg(role)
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

/// The parent takes the baby's standard offer.
pub(super) fn takes_standard_offer(parent: &mut Attempt, now: MonoMs) -> Option<Vec<AttemptEvent>> {
    let offer = offer_sdp(&fpc(0xaa));
    parent.on_remote_description(now, peer(BABY_AID, SdpType::Offer, &offer))
}

/// The baby takes the parent's standard answer.
pub(super) fn takes_standard_answer(baby: &mut Attempt, now: MonoMs) -> Option<Vec<AttemptEvent>> {
    let answer = answer_sdp(&fpc(0xcc));
    baby.on_remote_description(now, peer(PARENT_AID, SdpType::Answer, &answer))
}

/// A baby that offered and a parent that took the offer and answered; the baby has not read
/// the answer yet.
pub(super) fn offered_pair(
    baby_cfg: AttemptConfig,
    parent_cfg: AttemptConfig,
) -> (Attempt, Attempt) {
    let mut baby = Attempt::new(baby_cfg, at(0));
    let mut parent = Attempt::new(parent_cfg, at(0));
    baby.on_local_description(at(1), desc(SdpType::Offer, &offer_sdp(&fpc(0xaa))));
    takes_standard_offer(&mut parent, at(2)).unwrap();
    parent.on_local_description(at(3), desc(SdpType::Answer, &answer_sdp(&fpc(0xcc))));
    (baby, parent)
}

/// Wires two attempts up to an open DataChannel with the standard SDPs.
pub(super) fn open_wired(baby_cfg: AttemptConfig, parent_cfg: AttemptConfig) -> OpenPair {
    let (mut baby, mut parent) = offered_pair(baby_cfg, parent_cfg);
    baby.on_remote_description(
        at(4),
        peer(PARENT_AID, SdpType::Answer, &answer_sdp(&fpc(0xcc))),
    )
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

/// Wires a baby and a parent with the same PSK up to an open DataChannel; the proofs are not
/// delivered yet.
pub(super) fn open_pair() -> OpenPair {
    open_wired(cfg(Role::Baby), cfg(Role::Parent))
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
    } = open_pair();
    parent.on_data_message(at(6), &baby_proof);
    baby.on_data_message(at(6), &parent_proof);
    (baby, parent)
}
