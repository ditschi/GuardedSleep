//! Encoding of DataChannel messages. Every variant belongs to one family (the same families as
//! the parser): [`family_of`] names the family of every variant exhaustively, so a new
//! [`DataMessage`] variant fails to compile until it is placed.

use serde_json::{Map, Value, json};

use super::invite::invite_fields;
use super::manage::manage_fields;
use super::{DataMessage, NoiseEventRef};
use crate::protocol::PROTOCOL_VERSION;
use crate::protocol::device_name::clean_device_name;
use crate::protocol::fields::json_number;

pub fn encode_data_message(m: &DataMessage) -> String {
    let fields = match family_of(m) {
        Family::Monitoring => monitoring_fields(m),
        Family::State => state_fields(m),
        Family::Hub => hub_fields(m),
        Family::Pairing => pairing_fields(m),
        Family::Talk => talk_fields(m),
        Family::Manage => manage_fields(m),
        Family::Invite => invite_fields(m),
    };
    // A family function that does not know its variant yields `null`, which no peer accepts and
    // the round-trip tests of every family catch.
    fields.map_or(Value::Null, Value::Object).to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    Monitoring,
    State,
    Hub,
    Pairing,
    Talk,
    Manage,
    Invite,
}

fn family_of(m: &DataMessage) -> Family {
    match m {
        DataMessage::Heartbeat { .. }
        | DataMessage::Listen { .. }
        | DataMessage::NoiseAlert { .. }
        | DataMessage::ProbeTest { .. }
        | DataMessage::PairProof { .. }
        | DataMessage::OpenSettings => Family::Monitoring,
        DataMessage::DeviceStatus(_)
        | DataMessage::MissedEvents { .. }
        | DataMessage::QuietRequest
        | DataMessage::SetNoiseGate { .. }
        | DataMessage::StopNotice
        | DataMessage::Mailboxes { .. } => Family::State,
        DataMessage::NoiseAck { .. }
        | DataMessage::NoiseAckedElsewhere { .. }
        | DataMessage::NoiseAckResult { .. }
        | DataMessage::NoiseClaimEnded { .. }
        | DataMessage::ChildState { .. }
        | DataMessage::ChildStateResult { .. }
        | DataMessage::ChildStateOther { .. }
        | DataMessage::ChildStateSeen { .. }
        | DataMessage::ReopenJoin => Family::Hub,
        DataMessage::ParentPin { .. }
        | DataMessage::PinAck { .. }
        | DataMessage::ParentProof { .. }
        | DataMessage::PlacesFull { .. }
        | DataMessage::PlacesRemoved { .. }
        | DataMessage::BabyProof { .. } => Family::Pairing,
        DataMessage::TalkRequest { .. }
        | DataMessage::TalkGrant { .. }
        | DataMessage::TalkDeny { .. }
        | DataMessage::TalkEnd { .. }
        | DataMessage::TalkPlayback { .. } => Family::Talk,
        DataMessage::ManageListRequest
        | DataMessage::ManagePlaces { .. }
        | DataMessage::ManageRemove { .. }
        | DataMessage::ManageResult { .. } => Family::Manage,
        DataMessage::InviteRequest
        | DataMessage::InviteOffer { .. }
        | DataMessage::InviteRefused { .. }
        | DataMessage::InviteCancel
        | DataMessage::InviteJoined { .. }
        | DataMessage::InviteDeclined
        | DataMessage::InviteConfirm { .. } => Family::Invite,
    }
}

/// A message: its `type`, the protocol version and the fields in the given order. A field that
/// is `None` is left out.
pub(super) fn message_with<const N: usize>(
    kind: &str,
    fields: [(&str, Option<Value>); N],
) -> Map<String, Value> {
    let mut o = Map::new();
    o.insert("type".into(), kind.into());
    o.insert("v".into(), PROTOCOL_VERSION.into());
    o.extend(
        fields
            .into_iter()
            .filter_map(|(key, value)| Some((key.to_owned(), value?))),
    );
    o
}

fn event_json(e: &NoiseEventRef) -> Value {
    json!({ "nonce": e.nonce, "seq": e.seq })
}

fn monitoring_fields(m: &DataMessage) -> Option<Map<String, Value>> {
    match m {
        DataMessage::Heartbeat {
            t,
            seq,
            battery,
            rms,
            loud,
            active,
            ack,
            ack_hold_ms,
        } => Some(message_with(
            "heartbeat",
            [
                ("t", Some(json_number(*t))),
                ("seq", Some((*seq).into())),
                ("battery", battery.map(json_number)),
                ("rms", rms.map(json_number)),
                ("loud", loud.then_some(Value::Bool(true))),
                ("active", active.then_some(Value::Bool(true))),
                ("ack", ack.map(|n| n.into())),
                ("ack_hold_ms", ack_hold_ms.map(|n| n.into())),
            ],
        )),
        DataMessage::Listen { enabled } => Some(message_with(
            "listen",
            [("enabled", Some((*enabled).into()))],
        )),
        DataMessage::NoiseAlert {
            rms,
            t,
            probe,
            event,
            reopen,
        } => Some(message_with(
            "noise_alert",
            [
                ("rms", Some(json_number(*rms))),
                ("t", Some(json_number(*t))),
                ("probe", probe.then_some(Value::Bool(true))),
                ("event", event.as_ref().map(event_json)),
                ("reopen", reopen.map(Value::Bool)),
            ],
        )),
        DataMessage::ProbeTest { t } => {
            Some(message_with("probe_test", [("t", Some(json_number(*t)))]))
        }
        DataMessage::PairProof { mac } => Some(message_with(
            "pair_proof",
            [("mac", Some(mac.as_str().into()))],
        )),
        DataMessage::OpenSettings => Some(message_with("open_settings", [])),
        _ => None,
    }
}

fn state_fields(m: &DataMessage) -> Option<Map<String, Value>> {
    match m {
        DataMessage::DeviceStatus(status) => {
            let mut o = message_with("device_status", []);
            if let Ok(Value::Object(fields)) = serde_json::to_value(status) {
                o.extend(fields);
            }
            Some(o)
        }
        DataMessage::MissedEvents {
            count,
            max_rms,
            complete,
            down_ms,
        } => Some(message_with(
            "missed_events",
            [
                ("count", Some((*count).into())),
                ("max_rms", Some(json_number(*max_rms))),
                ("complete", Some((*complete).into())),
                ("down_ms", Some((*down_ms).into())),
            ],
        )),
        DataMessage::QuietRequest => Some(message_with("quiet_request", [])),
        DataMessage::SetNoiseGate {
            threshold,
            hold_ms,
            window_ms,
        } => Some(message_with(
            "set_noise_gate",
            [
                ("threshold", threshold.map(json_number)),
                ("hold_ms", hold_ms.map(Into::into)),
                ("window_ms", window_ms.map(Into::into)),
            ],
        )),
        DataMessage::StopNotice => Some(message_with("stop_notice", [])),
        DataMessage::Mailboxes { mailboxes } => Some(message_with(
            "mailboxes",
            [("mailboxes", Some(json!(mailboxes)))],
        )),
        _ => None,
    }
}

/// The messages between a parent and a baby hub (`multi-parent-pairings`).
fn hub_fields(m: &DataMessage) -> Option<Map<String, Value>> {
    match m {
        DataMessage::NoiseAck { event } => Some(message_with(
            "noise_ack",
            [("event", Some(event_json(event)))],
        )),
        DataMessage::NoiseAckedElsewhere { event, since } => Some(message_with(
            "noise_acked_elsewhere",
            [
                ("event", Some(event_json(event))),
                ("since", Some((*since).into())),
            ],
        )),
        DataMessage::NoiseAckResult {
            event,
            delivered,
            nobody_else,
        } => Some(message_with(
            "noise_ack_result",
            [
                ("event", Some(event_json(event))),
                ("delivered", Some((*delivered).into())),
                ("nobody_else", Some((*nobody_else).into())),
            ],
        )),
        DataMessage::NoiseClaimEnded { event } => Some(message_with(
            "noise_claim_ended",
            [("event", Some(event_json(event)))],
        )),
        DataMessage::ReopenJoin => Some(message_with("reopen_join", [])),
        _ => None,
    }
}

fn pairing_fields(m: &DataMessage) -> Option<Map<String, Value>> {
    match m {
        DataMessage::ParentPin {
            secret,
            name,
            check,
        } => Some(message_with(
            "parent_pin",
            [
                ("secret", Some(json!(secret))),
                ("name", Some(clean_device_name(name).into())),
                ("check", check.as_ref().map(|c| c.as_str().into())),
            ],
        )),
        DataMessage::PinAck { name } => Some(message_with(
            "pin_ack",
            [("name", Some(clean_device_name(name).into()))],
        )),
        DataMessage::BabyProof { mac, name } => Some(proof_message("baby_proof", mac, name)),
        DataMessage::ParentProof { mac, name } => Some(proof_message("parent_proof", mac, name)),
        DataMessage::PlacesFull { mac } => Some(message_with(
            "places_full",
            [("mac", Some(mac.as_str().into()))],
        )),
        DataMessage::PlacesRemoved { mac } => Some(message_with(
            "places_removed",
            [("mac", Some(mac.as_str().into()))],
        )),
        _ => None,
    }
}

/// A proof message: the MAC, and the sender's device name (display data, outside the MAC).
fn proof_message(kind: &str, mac: &str, name: &str) -> Map<String, Value> {
    message_with(
        kind,
        [
            ("mac", Some(mac.into())),
            ("name", Some(clean_device_name(name).into())),
        ],
    )
}

fn talk_fields(m: &DataMessage) -> Option<Map<String, Value>> {
    match m {
        DataMessage::TalkRequest { id } => {
            Some(message_with("talk_request", [("id", Some((*id).into()))]))
        }
        DataMessage::TalkGrant { id, max_ms } => Some(message_with(
            "talk_grant",
            [
                ("id", Some((*id).into())),
                ("max_ms", Some((*max_ms).into())),
            ],
        )),
        DataMessage::TalkDeny { id, reason } => {
            let mut o = message_with("talk_deny", [("id", Some((*id).into()))]);
            // `{ "kind": "cooldown", "retry_in_ms": n }` flattens into `reason` and `retry_in_ms`.
            if let Some(Value::Object(r)) = reason.and_then(|r| serde_json::to_value(r).ok()) {
                put_flattened_reason(&mut o, r);
            }
            Some(o)
        }
        DataMessage::TalkEnd { id, reason } => Some(message_with(
            "talk_end",
            [
                ("id", Some((*id).into())),
                ("reason", reason.and_then(|r| serde_json::to_value(r).ok())),
            ],
        )),
        DataMessage::TalkPlayback { id, result } => Some(message_with(
            "talk_playback",
            [("id", Some((*id).into())), ("result", Some(json!(result)))],
        )),
        _ => None,
    }
}

fn put_flattened_reason(o: &mut Map<String, Value>, mut reason: Map<String, Value>) {
    if let Some(kind) = reason.remove("kind") {
        o.insert("reason".into(), kind);
    }
    o.extend(reason);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_places_full_outcome_is_encoded_with_its_tag() {
        let text = encode_data_message(&DataMessage::PlacesFull { mac: "tag".into() });
        let v: Value = serde_json::from_str(&text).expect("a JSON object");
        assert_eq!(v["type"], "places_full");
        assert_eq!(v["mac"], "tag");
    }
}
