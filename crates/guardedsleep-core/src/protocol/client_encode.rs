//! What a client sends to the signaling relay.

use serde_json::{Map, Value, json};

use super::PROTOCOL_VERSION;
use super::Role;

const MAX_ID_LEN: usize = 128;

pub fn encode_hello(role: Role, room_id: &str) -> String {
    json!({ "type": "hello", "role": role.as_str(), "roomId": room_id, "protocolVersion": PROTOCOL_VERSION })
        .to_string()
}

pub fn encode_signal(room_id: &str, to: Option<&str>, payload: Value) -> String {
    let mut m = Map::new();
    m.insert("type".into(), "signal".into());
    m.insert("roomId".into(), room_id.into());
    if let Some(to) = to.filter(|t| !t.is_empty()) {
        m.insert("to".into(), to.into());
    }
    m.insert("payload".into(), payload);
    Value::Object(m).to_string()
}

pub fn valid_room_id(room_id: &str) -> bool {
    !room_id.is_empty() && room_id.len() <= MAX_ID_LEN
}

pub fn encode_ping() -> String {
    json!({ "type": "ping" }).to_string()
}

/// Joins a relay that requires admission. It replaces `hello` and carries no room id: the relay
/// finds the pairing from the key that verifies `mac`, which is `admission_mac(key, challenge)`
/// over the nonce of this connection's `challenge`.
pub fn encode_admit(role: Role, mac: &str) -> String {
    json!({
        "type": "admit",
        "role": role.as_str(),
        "protocolVersion": PROTOCOL_VERSION,
        "mac": mac,
    })
    .to_string()
}
