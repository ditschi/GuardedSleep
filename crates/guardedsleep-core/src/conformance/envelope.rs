//! Conformance cases for the sealed envelope (`envelope_key`, `envelope_seal`, `envelope_open`).
//! Compiled only for tests and the `conformance` cargo feature: it needs fixed-nonce sealing and
//! raw key export, which a release build must not contain.

use chacha20::ChaCha20Rng;
use chacha20::rand_core::SeedableRng;
use serde_json::{Value, json};

use super::Handler;
use super::case::Case;
use super::hex::{from_hex, to_hex};
use crate::envelope::{
    CHALLENGE_LEN, Frame, MessageClass, NONCE_LEN, Opened, Purpose, SecretKey, SessionId,
    SessionState, TagKey, derive_key, seal_with_nonce,
};

pub(super) const KINDS: &[(&str, Handler)] = &[
    ("envelope_key", envelope_key_case),
    ("envelope_seal", envelope_seal),
    ("envelope_open", envelope_open),
];

fn envelope_key_case(case: &Case) -> Result<Value, String> {
    let psk = case.psk()?;
    let purpose = Purpose::from_name(case.str("purpose")?).ok_or("bad purpose")?;
    let key = derive_key(&psk, purpose).ok_or("empty psk")?;
    Ok(Value::String(to_hex(key.as_bytes())))
}

fn session_field(case: &Case, k: &str) -> Result<SessionId, String> {
    session_from_hex(case.str(k)?)
}

fn session_from_hex(text: &str) -> Result<SessionId, String> {
    let bytes = from_hex(text).ok_or("bad hex")?;
    let arr: [u8; 16] = bytes.try_into().map_err(|_| "session must be 16 bytes")?;
    Ok(SessionId::new(arr))
}

/// An optional 16-byte hex field; absent means all zeros.
fn challenge_field(case: &Case, k: &str) -> Result<[u8; CHALLENGE_LEN], String> {
    match case.0.get(k).and_then(Value::as_str) {
        None => Ok([0; CHALLENGE_LEN]),
        Some(text) => from_hex(text)
            .and_then(|b| b.try_into().ok())
            .ok_or_else(|| format!("{k} must be 16 bytes")),
    }
}

/// An optional 32-byte hex pin tag key; absent means no tag.
fn tag_key_field(case: &Case) -> Result<Option<TagKey>, String> {
    match case.0.get("tag_key").and_then(Value::as_str) {
        None => Ok(None),
        Some(text) => from_hex(text)
            .and_then(|b| <[u8; 32]>::try_from(b).ok())
            .map(|k| Some(TagKey(k)))
            .ok_or_else(|| "tag_key must be 32 bytes".to_owned()),
    }
}

fn seal_key(case: &Case) -> Result<SecretKey, String> {
    derive_key(&case.psk()?, Purpose::Seal).ok_or_else(|| "empty psk".to_owned())
}

/// The frame an `envelope_seal` case describes, of the given class.
fn frame_of(case: &Case, class: MessageClass) -> Result<Frame, String> {
    Ok(Frame {
        role: case.role("role")?,
        class,
        recipient: session_field(case, "recipient_session")?,
        sender: session_field(case, "sender_session")?,
        seq: u32::try_from(case.uint("seq")?).map_err(|_| "missing seq".to_owned())?,
        challenge: challenge_field(case, "challenge")?,
        echo: challenge_field(case, "echo")?,
        tag_key: tag_key_field(case)?,
    })
}

/// The message to seal; "message_repeat" builds large messages without a huge vector file.
fn message_of(case: &Case) -> Result<Vec<u8>, String> {
    let message = case.str("message")?.as_bytes().to_vec();
    match case.0.get("message_repeat").and_then(Value::as_u64) {
        Some(n) => Ok(message.repeat(usize::try_from(n).map_err(|e| e.to_string())?)),
        None => Ok(message),
    }
}

/// Seals with a fixed nonce, so the output is a reproducible golden value.
fn envelope_seal(case: &Case) -> Result<Value, String> {
    let key = seal_key(case)?;
    let class = MessageClass::from_name(case.str("class")?).ok_or("bad class")?;
    let nonce: [u8; NONCE_LEN] = from_hex(case.str("nonce")?)
        .and_then(|b| b.try_into().ok())
        .ok_or("nonce must be 24 bytes")?;
    let frame = frame_of(case, class)?;
    let message = message_of(case)?;
    Ok(match seal_with_nonce(&key, &frame, &message, nonce) {
        Ok(sealed) => json!({ "ok": to_hex(&sealed.bytes) }),
        Err(e) => json!({ "error": format!("{e:?}").to_ascii_lowercase() }),
    })
}

/// The receiver state of an `envelope_open` case: its own session, the confirmed peer and the
/// retired sessions.
fn receiver_state(case: &Case) -> Result<SessionState, String> {
    let peer = case
        .0
        .get("peer_session")
        .and_then(Value::as_str)
        .map(session_from_hex)
        .transpose()?;
    let retired: Vec<SessionId> = case
        .0
        .get("retired_sessions")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|v| session_from_hex(v.as_str().unwrap_or_default()))
                .collect::<Result<_, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    Ok(SessionState::with_peer(
        case.role("role")?,
        session_field(case, "own_session")?,
        peer,
        &retired,
    ))
}

/// The seed of the generator that draws the challenges of replies: 32 bytes of 0x42 by default.
fn challenge_rng(case: &Case) -> Result<ChaCha20Rng, String> {
    let seed = match case.0.get("rng_seed").and_then(Value::as_str) {
        None => Some([0x42; 32]),
        Some(t) => from_hex(t).and_then(|b| b.try_into().ok()),
    };
    Ok(ChaCha20Rng::from_seed(seed.ok_or("bad rng_seed")?))
}

/// The monotonic time each envelope arrives at: `times`, or 10 s apart.
fn arrival_time(times: &Option<Vec<u64>>, i: usize) -> Result<u64, String> {
    match times {
        Some(t) => Ok(*t.get(i).ok_or("times shorter than envelopes")?),
        None => Ok(u64::try_from(i).map_err(|e| e.to_string())? * 10_000),
    }
}

fn opened_json(o: &Opened) -> Value {
    json!({
        "class": o.class.name(),
        "sender_session": to_hex(o.sender_session.as_bytes()),
        "recipient_session": to_hex(o.recipient_session.as_bytes()),
        "seq": o.seq,
        "message": String::from_utf8_lossy(&o.message),
        "confirmed": o.confirmed,
        "reply": o.reply.as_ref().map(|r| json!({
            "to": to_hex(r.to.as_bytes()),
            "challenge": to_hex(&r.challenge),
            "echo": to_hex(&r.echo),
        })),
    })
}

/// Opens a sequence of envelopes in one receiver state; the result has one entry per envelope.
/// The challenges of replies come from a generator seeded with `rng_seed`, so the golden output is
/// reproducible. `times` (monotonic ms per envelope) defaults to 10 s apart.
fn envelope_open(case: &Case) -> Result<Value, String> {
    let key = seal_key(case)?;
    let mut state = receiver_state(case)?;
    let mut rng = challenge_rng(case)?;
    let envelopes = case
        .0
        .get("envelopes")
        .and_then(Value::as_array)
        .ok_or("missing envelopes")?;
    let times: Option<Vec<u64>> = case
        .0
        .get("times")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_u64).collect());
    let mut results = Vec::with_capacity(envelopes.len());
    for (i, e) in envelopes.iter().enumerate() {
        let bytes = from_hex(e.as_str().unwrap_or_default()).ok_or("bad envelope hex")?;
        let now = arrival_time(&times, i)?;
        results.push(match state.open(&key, &mut rng, now, &bytes) {
            Ok(o) => json!({ "ok": opened_json(&o) }),
            Err(e) => json!({ "error": e.as_str() }),
        });
    }
    Ok(Value::Array(results))
}
