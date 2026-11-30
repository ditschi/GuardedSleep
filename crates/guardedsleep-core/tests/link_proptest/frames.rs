//! The JSON frames and SDPs the random inputs are built from.

use guardedsleep_core::pairing::derive_room_id;
use proptest::prelude::*;
use serde_json::{Value, json};

pub const PSK: [u8; 32] = [5; 32];
pub const AIDS: [&str; 3] = [
    "00000000000000000000000000000001",
    "00000000000000000000000000000002",
    "ffffffffffffffffffffffffffffffff",
];

/// A well-formed fingerprint, and a second one that differs from it.
pub const FP_AABB: &str = "AA:BB:CC:DD:AA:BB:CC:DD:AA:BB:CC:DD:AA:BB:CC:DD:AA:BB:CC:DD:AA:BB:CC:DD:AA:BB:CC:DD:AA:BB:CC:DD";
pub const FP_CCDD: &str = "CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD:CC:DD";

pub fn room() -> String {
    derive_room_id(&PSK)
}

/// An SDP with the two audio lines (monitoring `sendonly`, talk `recvonly`) and one fingerprint.
pub fn sdp(fp: &str) -> String {
    format!(
        "v=0\r\nm=audio 9 X 1\r\na=sendonly\r\nm=audio 9 X 1\r\na=recvonly\r\na=fingerprint:sha-256 {fp}\r\n"
    )
}

pub fn error_frame(code: &str) -> String {
    json!({"type":"error","code":code,"message":"x"}).to_string()
}

pub fn welcome_frame(room_id: &str) -> String {
    json!({"type":"welcome","clientId":"a","roomId":room_id}).to_string()
}

/// A `members` frame; each peer is a client id and its role.
pub fn members_frame(peers: &[(&str, &str)]) -> String {
    let peers: Vec<Value> = peers
        .iter()
        .map(|(id, role)| json!({"clientId":id,"role":role}))
        .collect();
    json!({"type":"members","peers":peers}).to_string()
}

/// One of the `members` frames of `sets`, each equally likely.
pub fn members_choice(sets: &[&[(&str, &str)]]) -> impl Strategy<Value = String> {
    let frames: Vec<String> = sets.iter().map(|peers| members_frame(peers)).collect();
    prop::sample::select(frames)
}

/// An error frame with one of `codes`.
pub fn error_choice(codes: Vec<&'static str>) -> impl Strategy<Value = String> {
    prop::sample::select(codes).prop_map(error_frame)
}

/// A relayed `signal` frame carrying `payload` from client `from`.
pub fn signal_frame(from: &str, payload: Value) -> String {
    json!({"type":"signal","from":from,"payload":payload}).to_string()
}

pub fn ice_payload(aid: &str) -> Value {
    json!({"type":"ice","aid":aid,"candidate":{"candidate":"c","sdpMid":"0","sdpMLineIndex":0}})
}

pub fn request_offer_payload(aid: &str) -> Value {
    json!({"type":"request_offer","aid":aid})
}

pub fn stop_notice_payload() -> Value {
    json!({"type":"stop_notice"})
}
