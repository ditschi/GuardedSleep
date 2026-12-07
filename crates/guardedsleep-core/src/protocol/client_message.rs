//! Messages from a client to the signaling relay, as the relay reads them.

use serde::Serialize;
use serde_json::{Map, Value};

use super::Role;
use super::client_encode::valid_room_id;
use super::fields::object;

/// A message from a client to the signaling relay. Mirrors `parseClientMessage` of the TypeScript
/// package, plus the admission `admit`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Ping,
    Hello {
        role: Role,
        room_id: String,
        protocol_version: u64,
    },
    /// No room id: the relay learns the pairing from the key that verifies `mac`.
    Admit {
        role: Role,
        protocol_version: u64,
        /// 64 lowercase hex characters.
        mac: String,
    },
    Signal {
        /// Required on a relay that serves rooms by id; a relay that admits by key ignores it, so
        /// a LAN client never has to know or send one.
        room_id: Option<String>,
        to: Option<String>,
        payload: Value,
    },
}

/// What `hello` and `admit` share: who joins under which protocol version.
struct Join {
    role: Role,
    protocol_version: u64,
}

fn protocol_version_of(v: &Value) -> Option<u64> {
    let n = v.as_number()?;
    n.as_u64().or_else(|| {
        n.as_f64()
            .filter(|f| f.fract() == 0.0 && (0.0..9.0e15).contains(f))
            .map(|f| f as u64)
    })
}

/// Untrusted input from a client; `None` for anything malformed.
pub fn parse_client_message(raw: &str) -> Option<ClientMessage> {
    let o = object(raw)?;
    match o.get("type")?.as_str()? {
        "ping" => Some(ClientMessage::Ping),
        "hello" => parse_hello(&o),
        "admit" => parse_admit(&o),
        "signal" => parse_signal(&o),
        _ => None,
    }
}

fn parse_join(o: &Map<String, Value>) -> Option<Join> {
    Some(Join {
        role: Role::parse(o.get("role")?)?,
        protocol_version: protocol_version_of(o.get("protocolVersion")?)?,
    })
}

fn parse_hello(o: &Map<String, Value>) -> Option<ClientMessage> {
    let room_id = o.get("roomId")?.as_str()?;
    if !valid_room_id(room_id) {
        return None;
    }
    let join = parse_join(o)?;
    Some(ClientMessage::Hello {
        role: join.role,
        room_id: room_id.to_owned(),
        protocol_version: join.protocol_version,
    })
}

fn parse_admit(o: &Map<String, Value>) -> Option<ClientMessage> {
    let join = parse_join(o)?;
    let mac = o.get("mac")?.as_str()?;
    let lowercase_hex = mac.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    (mac.len() == 64 && lowercase_hex).then(|| ClientMessage::Admit {
        role: join.role,
        protocol_version: join.protocol_version,
        mac: mac.to_owned(),
    })
}

fn parse_signal(o: &Map<String, Value>) -> Option<ClientMessage> {
    let room_id = match o.get("roomId") {
        None => None,
        Some(Value::String(r)) if valid_room_id(r) => Some(r.clone()),
        Some(_) => return None,
    };
    let payload = o.get("payload")?.clone();
    let to = match o.get("to") {
        None => None,
        Some(Value::String(t)) if valid_room_id(t) => Some(t.clone()),
        Some(_) => return None,
    };
    Some(ClientMessage::Signal {
        room_id,
        to,
        payload,
    })
}
