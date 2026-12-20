//! The four child state messages (`one-quiet-rule` D5, `link-supervision` "Child state
//! messages"): strict parsing (a fixed set of keys, at most 512 bytes) and encoding. Who may send
//! which message is decided by the receiver, not here.
// aihealth: disable=primitive_obsession -- wire fields: ids, lease times and flags are plain numbers and words by the message contract

use serde_json::{Map, Value};

use super::DataMessage;
use super::encode::message_with;
use crate::protocol::child_state_wire::{ChildStateMode, ChildStateReason};
use crate::protocol::fields::as_uint;
use crate::protocol::words::strict_word;

/// The longest child state message, in bytes (the name of 64 four-byte characters fits).
pub(super) const MAX_CHILD_STATE_BYTES: usize = 512;

/// Whether `kind` is one of the four child state messages.
pub(super) fn is_child_state_kind(kind: &str) -> bool {
    matches!(
        kind,
        "child_state" | "child_state_result" | "child_state_other" | "child_state_seen"
    )
}

/// Whether `raw` is longer than [`MAX_CHILD_STATE_BYTES`] and names a child state message: the
/// baby counts such a frame as dropped (the parser refuses it as unknown).
pub(crate) fn is_oversize_child_state(raw: &str) -> bool {
    raw.len() > MAX_CHILD_STATE_BYTES
        && raw.contains("\"child_state")
        && serde_json::from_str::<Value>(raw)
            .ok()
            .and_then(|v| v.get("type")?.as_str().map(is_child_state_kind))
            .unwrap_or(false)
}

/// True when `o` has no key outside `allowed`.
fn only_keys(o: &Map<String, Value>, allowed: &[&str]) -> bool {
    o.keys().all(|k| allowed.contains(&k.as_str()))
}

fn flag(o: &Map<String, Value>, key: &str) -> Option<bool> {
    o.get(key)?.as_bool()
}

fn text(o: &Map<String, Value>, key: &str) -> Option<String> {
    Some(o.get(key)?.as_str()?.to_owned())
}

/// The `mode` and `reason` of a holder message or a relay: a reason only goes with an end, and a
/// lease of 0 only with an end or a none.
fn mode_and_reason(
    o: &Map<String, Value>,
    parent_side: bool,
) -> Option<(ChildStateMode, u64, Option<ChildStateReason>)> {
    let mode: ChildStateMode = strict_word(o, "mode")??;
    if parent_side && mode == ChildStateMode::None {
        return None;
    }
    let reason: Option<ChildStateReason> = strict_word(o, "reason")?;
    if reason.is_some() && mode != ChildStateMode::End {
        return None;
    }
    let closing = matches!(mode, ChildStateMode::End | ChildStateMode::None);
    // An end or a none may leave the lease out; a start or refresh must name it.
    let lease_ms = match o.get("lease_ms") {
        Some(v) => as_uint(v)?,
        None if closing => 0,
        None => return None,
    };
    (closing || lease_ms > 0).then_some((mode, lease_ms, reason))
}

pub(super) fn parse_child_state(kind: &str, o: &Map<String, Value>) -> Option<DataMessage> {
    match kind {
        "child_state" => {
            if !only_keys(o, &["type", "v", "id", "mode", "lease_ms", "reason"]) {
                return None;
            }
            let (mode, lease_ms, reason) = mode_and_reason(o, true)?;
            Some(DataMessage::ChildState {
                id: as_uint(o.get("id")?)?,
                mode,
                lease_ms,
                reason,
            })
        }
        "child_state_result" => {
            let keys = [
                "type",
                "v",
                "id",
                "delivered",
                "nobody_else",
                "held",
                "ask",
                "other_name",
            ];
            if !only_keys(o, &keys) {
                return None;
            }
            Some(DataMessage::ChildStateResult {
                id: as_uint(o.get("id")?)?,
                delivered: flag(o, "delivered")?,
                nobody_else: flag(o, "nobody_else")?,
                held: flag(o, "held")?,
                ask: flag(o, "ask")?,
                other_name: text(o, "other_name")?,
            })
        }
        "child_state_other" => {
            if !only_keys(
                o,
                &["type", "v", "id", "mode", "lease_ms", "reason", "name"],
            ) {
                return None;
            }
            let (mode, lease_ms, reason) = mode_and_reason(o, false)?;
            Some(DataMessage::ChildStateOther {
                id: as_uint(o.get("id")?)?,
                mode,
                lease_ms,
                reason,
                name: text(o, "name")?,
            })
        }
        "child_state_seen" => {
            if !only_keys(o, &["type", "v", "id"]) {
                return None;
            }
            Some(DataMessage::ChildStateSeen {
                id: as_uint(o.get("id")?)?,
            })
        }
        _ => None,
    }
}

/// The `mode`, `lease_ms` and `reason` entries that `child_state` and `child_state_other` share.
fn mode_fields(
    mode: ChildStateMode,
    lease_ms: u64,
    reason: Option<ChildStateReason>,
) -> [(&'static str, Option<Value>); 3] {
    [
        ("mode", Some(mode.word().into())),
        ("lease_ms", Some(lease_ms.into())),
        ("reason", reason.map(|r| r.word().into())),
    ]
}

pub(super) fn child_state_fields(m: &DataMessage) -> Option<Map<String, Value>> {
    match m {
        DataMessage::ChildStateResult {
            id,
            delivered,
            nobody_else,
            held,
            ask,
            other_name,
        } => Some(message_with(
            "child_state_result",
            [
                ("id", Some((*id).into())),
                ("delivered", Some((*delivered).into())),
                ("nobody_else", Some((*nobody_else).into())),
                ("held", Some((*held).into())),
                ("ask", Some((*ask).into())),
                ("other_name", Some(other_name.as_str().into())),
            ],
        )),
        DataMessage::ChildStateSeen { id } => Some(message_with(
            "child_state_seen",
            [("id", Some((*id).into()))],
        )),
        _ => mode_message(m),
    }
}

/// `child_state` and `child_state_other`: the same fields, the relay adds the holder's name.
fn mode_message(m: &DataMessage) -> Option<Map<String, Value>> {
    let (kind, id, parts, name) = match m {
        DataMessage::ChildState {
            id,
            mode,
            lease_ms,
            reason,
        } => ("child_state", id, (*mode, *lease_ms, *reason), None),
        DataMessage::ChildStateOther {
            id,
            mode,
            lease_ms,
            reason,
            name,
        } => (
            "child_state_other",
            id,
            (*mode, *lease_ms, *reason),
            Some(name),
        ),
        _ => return None,
    };
    let [mode, lease, reason] = mode_fields(parts.0, parts.1, parts.2);
    let mut o = message_with(kind, [("id", Some((*id).into())), mode, lease, reason]);
    if let Some(name) = name {
        o.insert("name".into(), name.as_str().into());
    }
    Some(o)
}
