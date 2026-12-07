//! Messages from the signaling relay to a client.

use serde::Serialize;
use serde_json::{Map, Value};

use super::Role;
use super::fields::{object, string_array};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    /// `ice_servers`: the optional `iceServers` field (STUN URLs, unvalidated; `ice.rs` binds them
    /// to the mailbox host). A field of the wrong shape is `None`: it never costs the `welcome`.
    /// `room_id` is `None` on a LAN relay: its `welcome` carries no room id (`gs-relay-admit/2`,
    /// a room id in clear on `ws://` would be a stable identifier). Whether `None` is acceptable
    /// is the caller's decision: only a LAN mailbox joins without one.
    Welcome {
        client_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        room_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        ice_servers: Option<Vec<String>>,
    },
    /// TURN (and STUN) URLs with a short-lived credential; only the shape is checked here.
    IceServers(IceServersFrame),
    Peer {
        peer_id: Option<String>,
    },
    Members {
        peers: Vec<Member>,
    },
    Signal {
        from: String,
        payload: Value,
    },
    Error {
        code: String,
        message: String,
    },
    Pong,
}

/// The relay's `ice_servers` message. Written by hand for `Debug` so the credential never prints.
#[derive(Clone, PartialEq, Serialize)]
pub struct IceServersFrame {
    pub urls: Vec<String>,
    pub username: String,
    pub credential: String,
    pub ttl: u64,
}

impl std::fmt::Debug for IceServersFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IceServersFrame")
            .field("urls", &self.urls)
            .field("username", &"<redacted>")
            .field("credential", &"<redacted>")
            .field("ttl", &self.ttl)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Member {
    pub client_id: String,
    pub role: Role,
}

const ERROR_CODES: &[&str] = &[
    "BAD_JSON",
    "UNSUPPORTED_PROTOCOL",
    "INVALID_MESSAGE",
    "ROOM_FULL",
    "NOT_JOINED",
    "BABY_TAKEN",
    "PARENT_CAP",
    "SIGNAL_TARGET_REQUIRED",
    "RATE_LIMITED",
    "ADMISSION_REQUIRED",
    "ADMISSION_FAILED",
];

/// Untrusted input from the signaling server; `None` for anything malformed.
pub fn parse_server_message(raw: &str) -> Option<ServerMessage> {
    let o = object(raw)?;
    let kind = o.get("type")?.as_str()?;
    match kind {
        "pong" => Some(ServerMessage::Pong),
        "welcome" => parse_welcome(&o),
        "ice_servers" => parse_ice_servers(&o),
        "peer" => parse_peer(&o),
        "members" => parse_members(&o),
        "signal" => parse_signal(&o),
        "error" => parse_error(&o),
        _ => None,
    }
}

fn parse_welcome(o: &Map<String, Value>) -> Option<ServerMessage> {
    Some(ServerMessage::Welcome {
        client_id: o.get("clientId")?.as_str()?.to_owned(),
        // Absent is a LAN relay's `welcome`; present but not a string is malformed.
        room_id: match o.get("roomId") {
            None => None,
            Some(v) => Some(v.as_str()?.to_owned()),
        },
        ice_servers: o.get("iceServers").and_then(string_array),
    })
}

fn parse_ice_servers(o: &Map<String, Value>) -> Option<ServerMessage> {
    Some(ServerMessage::IceServers(IceServersFrame {
        urls: string_array(o.get("urls")?)?,
        username: o.get("username")?.as_str()?.to_owned(),
        credential: o.get("credential")?.as_str()?.to_owned(),
        ttl: o.get("ttl")?.as_u64()?,
    }))
}

fn parse_peer(o: &Map<String, Value>) -> Option<ServerMessage> {
    match o.get("peerId")? {
        Value::Null => Some(ServerMessage::Peer { peer_id: None }),
        Value::String(s) => Some(ServerMessage::Peer {
            peer_id: Some(s.clone()),
        }),
        _ => None,
    }
}

fn parse_members(o: &Map<String, Value>) -> Option<ServerMessage> {
    let peers = o
        .get("peers")?
        .as_array()?
        .iter()
        .map(parse_member)
        .collect::<Option<Vec<_>>>()?;
    Some(ServerMessage::Members { peers })
}

fn parse_member(item: &Value) -> Option<Member> {
    let rec = item.as_object()?;
    Some(Member {
        client_id: rec.get("clientId")?.as_str()?.to_owned(),
        role: Role::parse(rec.get("role")?)?,
    })
}

fn parse_signal(o: &Map<String, Value>) -> Option<ServerMessage> {
    Some(ServerMessage::Signal {
        from: o.get("from")?.as_str()?.to_owned(),
        payload: o.get("payload")?.clone(),
    })
}

fn parse_error(o: &Map<String, Value>) -> Option<ServerMessage> {
    let code = o.get("code")?.as_str()?;
    if !ERROR_CODES.contains(&code) {
        return None;
    }
    Some(ServerMessage::Error {
        code: code.to_owned(),
        message: o.get("message")?.as_str()?.to_owned(),
    })
}
