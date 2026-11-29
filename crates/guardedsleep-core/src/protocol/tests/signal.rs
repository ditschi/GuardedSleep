//! Signal payloads: attempt ids, ICE bundles and the JSON round trip.

use serde_json::{Value, json};

use super::common::AID;
use crate::protocol::{
    IceCandidate, MAX_BUNDLED_CANDIDATES, SignalPayload, parse_signal_payload, signal_payload_json,
};

fn sdp(aid: &str) -> Value {
    json!({ "type": "sdp", "aid": aid, "sdp": { "type": "offer", "sdp": "x" } })
}

fn sdp_replying_to(re: Value) -> Value {
    json!({ "type": "sdp", "aid": AID, "re": re, "sdp": { "type": "offer", "sdp": "x" } })
}

fn candidate(n: u32, with_mid: bool) -> IceCandidate {
    IceCandidate {
        candidate: format!("candidate:{n}"),
        sdp_mid: with_mid.then(|| "0".to_owned()),
        sdp_m_line_index: with_mid.then_some(0),
    }
}

#[test]
fn an_sdp_needs_a_valid_aid() {
    assert!(parse_signal_payload(&sdp(AID)).is_some());
    for bad in ["short".to_owned(), AID.to_uppercase(), "g".repeat(32)] {
        assert!(parse_signal_payload(&sdp(&bad)).is_none(), "{bad}");
    }
}

#[test]
fn every_payload_kind_needs_an_aid_except_the_stop() {
    for payload in [
        json!({"type":"sdp","sdp":{"type":"offer","sdp":"x"}}),
        json!({"type":"ice","candidate":{"candidate":"c"}}),
        json!({"type":"request_offer"}),
    ] {
        assert!(parse_signal_payload(&payload).is_none(), "{payload}");
    }
    assert_eq!(
        parse_signal_payload(&json!({"type":"request_offer","aid":AID})),
        Some(SignalPayload::RequestOffer { aid: AID.into() })
    );
}

#[test]
fn the_reply_id_of_an_offer_must_be_a_valid_aid_too() {
    assert!(parse_signal_payload(&sdp_replying_to(json!(AID))).is_some());
    assert!(parse_signal_payload(&sdp_replying_to(json!("nope"))).is_none());
    assert!(parse_signal_payload(&sdp_replying_to(json!(5))).is_none());
}

#[test]
fn the_stop_carries_nothing_and_a_leftover_mac_is_ignored() {
    for stop in [
        json!({"type":"stop_notice"}),
        json!({"type":"stop_notice","aid":AID,"mac":"ab".repeat(32)}),
    ] {
        assert_eq!(parse_signal_payload(&stop), Some(SignalPayload::StopNotice));
    }
}

fn bundle(candidates: &str) -> Value {
    serde_json::from_str(&format!(
        r#"{{"type":"ice","aid":"{AID}","candidates":[{candidates}]}}"#
    ))
    .unwrap()
}

#[test]
fn an_ice_bundle_is_never_empty_or_oversized() {
    let one = r#"{"candidate":"candidate:1","sdpMid":"0","sdpMLineIndex":0}"#;
    let of_size = |n: usize| bundle(&vec![one; n].join(","));
    assert!(parse_signal_payload(&of_size(0)).is_none());
    assert!(parse_signal_payload(&of_size(1)).is_some());
    assert!(parse_signal_payload(&of_size(MAX_BUNDLED_CANDIDATES)).is_some());
    assert!(parse_signal_payload(&of_size(MAX_BUNDLED_CANDIDATES + 1)).is_none());
    assert!(parse_signal_payload(&bundle(&format!("{one},7"))).is_none());
}

#[test]
fn signal_payloads_round_trip() {
    let all = vec![
        SignalPayload::Sdp {
            aid: AID.into(),
            sdp_type: "answer".into(),
            sdp: "v=0".into(),
            re: None,
        },
        SignalPayload::Sdp {
            aid: AID.into(),
            sdp_type: "offer".into(),
            sdp: "v=0".into(),
            re: Some("ffeeddccbbaa99887766554433221100".into()),
        },
        SignalPayload::Ice {
            aid: AID.into(),
            candidate: candidate(1, true),
        },
        SignalPayload::IceBundle {
            aid: AID.into(),
            candidates: vec![candidate(1, true), candidate(2, false)],
        },
        SignalPayload::RequestOffer { aid: AID.into() },
        SignalPayload::StopNotice,
    ];
    for p in all {
        assert_eq!(parse_signal_payload(&signal_payload_json(&p)), Some(p));
    }
}
