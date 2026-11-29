//! The payloads inside `signal` messages (sealed in envelopes on every mailbox).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// Most candidates one `ice` message may carry (an 8 KiB envelope holds about 30 of them).
pub const MAX_BUNDLED_CANDIDATES: usize = 24;

/// Attempt id: 128 random bits as 32 lowercase hex characters. It filters stale candidates and
/// offers; it is never a trust decision (ADR-017 §3).
pub fn valid_aid(aid: &str) -> bool {
    aid.len() == 32 && aid.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Payload carried inside `signal` messages. `aid` identifies the sender's attempt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SignalPayload {
    Sdp {
        aid: String,
        sdp_type: String,
        sdp: String,
        /// Offers only: the `request_offer` id this offer answers, so the parent can adopt it as
        /// its own attempt id and the baby can reject answers of superseded attempts.
        re: Option<String>,
    },
    Ice {
        aid: String,
        candidate: IceCandidate,
    },
    /// Several candidates in one message (`{"type":"ice","aid":..,"candidates":[..]}`): the shape
    /// `Link` sends on every mailbox, because on a public relay every message is an event with a
    /// budget (`signaling-mailboxes`, "Event budget on public relays"). The single-candidate
    /// shape is still accepted.
    IceBundle {
        aid: String,
        candidates: Vec<IceCandidate>,
    },
    /// Parent to baby: "offer me a fresh attempt"; `aid` is the parent's id for that attempt.
    RequestOffer { aid: String },
    /// Deliberate stop of the sending link (ADR-017 §7). It carries nothing: the sealed envelope
    /// authenticates it and binds it to the receiver's session and the sender's session
    /// (`signaling-mailboxes`, "Session-bound freshness"), which replaced the old stop MAC.
    StopNotice,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct IceCandidate {
    pub candidate: String,
    pub sdp_mid: Option<String>,
    pub sdp_m_line_index: Option<u32>,
}

/// An attempt id value, `None` unless it is a valid one.
fn aid_value(v: &Value) -> Option<String> {
    let a = v.as_str()?;
    valid_aid(a).then(|| a.to_owned())
}

fn aid_field(o: &Map<String, Value>) -> Option<String> {
    aid_value(o.get("aid")?)
}

pub fn parse_signal_payload(v: &Value) -> Option<SignalPayload> {
    let o = v.as_object()?;
    match o.get("type")?.as_str()? {
        "sdp" => parse_sdp(o),
        "ice" => parse_ice(o),
        "request_offer" => Some(SignalPayload::RequestOffer { aid: aid_field(o)? }),
        "stop_notice" => Some(SignalPayload::StopNotice),
        _ => None,
    }
}

fn parse_sdp(o: &Map<String, Value>) -> Option<SignalPayload> {
    let sdp = o.get("sdp")?.as_object()?;
    let sdp_type = sdp.get("type")?.as_str()?;
    if sdp_type != "offer" && sdp_type != "answer" {
        return None;
    }
    let re = match o.get("re") {
        None => None,
        Some(v) => Some(aid_value(v)?),
    };
    Some(SignalPayload::Sdp {
        aid: aid_field(o)?,
        sdp_type: sdp_type.to_owned(),
        sdp: sdp.get("sdp")?.as_str()?.to_owned(),
        re,
    })
}

fn parse_ice(o: &Map<String, Value>) -> Option<SignalPayload> {
    let Some(list) = o.get("candidates") else {
        return Some(SignalPayload::Ice {
            aid: aid_field(o)?,
            candidate: parse_candidate(o.get("candidate")?)?,
        });
    };
    let list = list.as_array()?;
    if list.is_empty() || list.len() > MAX_BUNDLED_CANDIDATES {
        return None;
    }
    Some(SignalPayload::IceBundle {
        aid: aid_field(o)?,
        candidates: list
            .iter()
            .map(parse_candidate)
            .collect::<Option<Vec<_>>>()?,
    })
}

fn parse_candidate(c: &Value) -> Option<IceCandidate> {
    let c = c.as_object()?;
    Some(IceCandidate {
        candidate: c.get("candidate")?.as_str()?.to_owned(),
        sdp_mid: c.get("sdpMid").and_then(Value::as_str).map(str::to_owned),
        sdp_m_line_index: c
            .get("sdpMLineIndex")
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok()),
    })
}

fn candidate_json(candidate: &IceCandidate) -> Value {
    let mut c = Map::new();
    c.insert("candidate".into(), candidate.candidate.clone().into());
    c.insert(
        "sdpMid".into(),
        candidate
            .sdp_mid
            .clone()
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    c.insert(
        "sdpMLineIndex".into(),
        candidate
            .sdp_m_line_index
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    Value::Object(c)
}

pub fn signal_payload_json(p: &SignalPayload) -> Value {
    match p {
        SignalPayload::Sdp {
            aid,
            sdp_type,
            sdp,
            re,
        } => {
            let mut o = Map::new();
            o.insert("type".into(), "sdp".into());
            o.insert("aid".into(), aid.clone().into());
            if let Some(re) = re {
                o.insert("re".into(), re.clone().into());
            }
            o.insert("sdp".into(), json!({ "type": sdp_type, "sdp": sdp }));
            Value::Object(o)
        }
        SignalPayload::Ice { aid, candidate } => {
            json!({ "type": "ice", "aid": aid, "candidate": candidate_json(candidate) })
        }
        SignalPayload::IceBundle { aid, candidates } => json!({
            "type": "ice",
            "aid": aid,
            "candidates": candidates.iter().map(candidate_json).collect::<Vec<_>>(),
        }),
        SignalPayload::RequestOffer { aid } => json!({ "type": "request_offer", "aid": aid }),
        SignalPayload::StopNotice => json!({ "type": "stop_notice" }),
    }
}
