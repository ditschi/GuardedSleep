//! Parsing of untrusted DataChannel messages. Every kind belongs to one family; the families are
//! tried in turn, and a kind none of them knows is unknown.

use serde_json::{Map, Value};

use super::invite::parse_invite;
use super::manage::parse_manage;
use super::{DataMessage, NoiseEventRef};
use crate::invite::InviteMailbox;
use crate::noise::validate_gate_params;
use crate::protocol::device_name::clean_device_name;
use crate::protocol::device_status::DeviceStatus;
use crate::protocol::fields::{as_uint, mac_field, object};
use crate::protocol::scalars::{UNIT_INTERVAL, opt_bool, opt_number_in, opt_uint};
use crate::protocol::talk_wire::{PlaybackResult, TalkDenyReason};
use crate::protocol::words::{WireWord, opt_word};
use crate::protocol::{LEGACY_PROTOCOL_VERSION, PROTOCOL_VERSION};

/// The protocol versions a message may carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WireVersion {
    /// Only the kinds v2 had.
    V2,
    V3,
}

impl WireVersion {
    fn number(self) -> u32 {
        match self {
            WireVersion::V2 => LEGACY_PROTOCOL_VERSION,
            WireVersion::V3 => PROTOCOL_VERSION,
        }
    }
}

/// Untrusted input from the remote peer (protocol v3); `None` for unknown or malformed messages.
pub fn parse_data_message(raw: &str) -> Option<DataMessage> {
    parse_versioned(raw, WireVersion::V3)
}

/// v2 characterization parser: only `v: 2` and only the message kinds v2 had. It exists so the
/// golden `parse_data` vectors keep agreeing with the TypeScript v2 client.
pub fn parse_data_message_v2_legacy(raw: &str) -> Option<DataMessage> {
    parse_versioned(raw, WireVersion::V2)
}

fn versioned(o: &Map<String, Value>, version: WireVersion) -> bool {
    o.get("v").and_then(Value::as_f64) == Some(f64::from(version.number()))
}

/// The longest DataChannel message the core reads; a longer frame is dropped before any parsing.
/// The largest legal message is a list of ten places with 64-character names, about 4 KiB at the
/// worst, so the bound leaves a wide margin and still stops a trusted peer from making the baby
/// parse megabytes.
pub(crate) const MAX_DATA_MESSAGE_BYTES: usize = 16 * 1024;

fn parse_versioned(raw: &str, version: WireVersion) -> Option<DataMessage> {
    if raw.len() > MAX_DATA_MESSAGE_BYTES {
        return None;
    }
    let o = object(raw)?;
    if !versioned(&o, version) {
        return None;
    }
    let monitoring = parse_monitoring(&o);
    if version == WireVersion::V2 {
        return monitoring;
    }
    monitoring
        .or_else(|| parse_state(&o))
        .or_else(|| parse_hub(&o))
        .or_else(|| parse_pairing(&o))
        .or_else(|| parse_talk(&o))
        .or_else(|| parse_manage(kind_of(&o)?, &o))
        .or_else(|| parse_invite(kind_of(&o)?, &o))
}

/// The `type` of a message; a message without a string `type` is unknown.
fn kind_of(o: &Map<String, Value>) -> Option<&str> {
    o.get("type")?.as_str()
}

/// The kinds v2 already had.
fn parse_monitoring(o: &Map<String, Value>) -> Option<DataMessage> {
    match kind_of(o)? {
        "heartbeat" => parse_heartbeat(o),
        "listen" => Some(DataMessage::Listen {
            enabled: o.get("enabled")?.as_bool()?,
        }),
        "noise_alert" => Some(DataMessage::NoiseAlert {
            rms: o.get("rms")?.as_f64()?.clamp(0.0, 1.0),
            t: o.get("t")?.as_f64()?,
            probe: o.get("probe") == Some(&Value::Bool(true)),
            event: o.get("event").and_then(parse_event_ref),
            reopen: opt_bool(o, "reopen")?,
        }),
        "probe_test" => Some(DataMessage::ProbeTest {
            t: o.get("t")?.as_f64()?,
        }),
        "pair_proof" => Some(DataMessage::PairProof { mac: mac_field(o)? }),
        "open_settings" => Some(DataMessage::OpenSettings),
        _ => None,
    }
}

/// An `event` field that is not exactly two small integers reads as absent.
fn parse_event_ref(v: &Value) -> Option<NoiseEventRef> {
    let field = |name: &str| u32::try_from(v.get(name)?.as_u64()?).ok();
    Some(NoiseEventRef {
        nonce: field("nonce")?,
        seq: field("seq")?,
    })
}

/// Sequence numbers and hold times stay far below this; anything above is not a heartbeat.
const MAX_ACK: u64 = 9_000_000_000_000_000;

fn parse_heartbeat(o: &Map<String, Value>) -> Option<DataMessage> {
    Some(DataMessage::Heartbeat {
        t: o.get("t")?.as_f64()?,
        seq: o.get("seq")?.as_f64().filter(|n| *n >= 0.0)? as u64,
        battery: opt_number_in(o, "battery", UNIT_INTERVAL)?,
        rms: opt_number_in(o, "rms", UNIT_INTERVAL)?,
        loud: opt_bool(o, "loud")?.unwrap_or(false),
        active: opt_bool(o, "active")?.unwrap_or(false),
        ack: opt_uint(o, "ack", MAX_ACK)?,
        ack_hold_ms: opt_uint(o, "ack_hold_ms", MAX_ACK)?,
    })
}

/// v3 kinds about the unit's state and the link.
fn parse_state(o: &Map<String, Value>) -> Option<DataMessage> {
    match kind_of(o)? {
        "device_status" => DeviceStatus::from_fields(o).map(DataMessage::DeviceStatus),
        "missed_events" => parse_missed_events(o),
        "quiet_request" => Some(DataMessage::QuietRequest),
        "set_noise_gate" => parse_set_noise_gate(o),
        "stop_notice" => Some(DataMessage::StopNotice),
        "mailboxes" => parse_mailboxes(o),
        _ => None,
    }
}

/// Types are strict (a present field of the wrong type rejects the message); the ranges are the
/// one check of `validate_gate_params`, and an empty request is no request.
fn parse_set_noise_gate(o: &Map<String, Value>) -> Option<DataMessage> {
    let threshold = opt_number_in(o, "threshold", f64::MIN..=f64::MAX)?;
    let hold_ms = opt_uint(o, "hold_ms", u64::MAX)?;
    let window_ms = opt_uint(o, "window_ms", u64::MAX)?;
    let f = validate_gate_params(threshold, hold_ms, window_ms)?;
    Some(DataMessage::SetNoiseGate {
        threshold: f.threshold,
        hold_ms: f.hold_ms,
        window_ms: f.window_ms,
    })
}

fn parse_missed_events(o: &Map<String, Value>) -> Option<DataMessage> {
    Some(DataMessage::MissedEvents {
        count: u32::try_from(as_uint(o.get("count")?)?).ok()?,
        max_rms: opt_number_in(o, "max_rms", UNIT_INTERVAL)??,
        complete: o.get("complete")?.as_bool()?,
        down_ms: as_uint(o.get("down_ms")?)?,
    })
}

fn parse_mailboxes(o: &Map<String, Value>) -> Option<DataMessage> {
    let list = o.get("mailboxes")?.as_array()?;
    if list.is_empty() || list.len() > crate::invite::MAX_MAILBOXES {
        return None;
    }
    let mailboxes = list
        .iter()
        .map(|m| serde_json::from_value::<InviteMailbox>(m.clone()).ok())
        .collect::<Option<Vec<_>>>()?;
    Some(DataMessage::Mailboxes { mailboxes })
}

/// v3 kinds between a parent and a baby hub (`multi-parent-pairings`).
fn parse_hub(o: &Map<String, Value>) -> Option<DataMessage> {
    match kind_of(o)? {
        "noise_ack" => Some(DataMessage::NoiseAck {
            event: parse_event_ref(o.get("event")?)?,
        }),
        "noise_acked_elsewhere" => Some(DataMessage::NoiseAckedElsewhere {
            event: parse_event_ref(o.get("event")?)?,
            since: as_uint(o.get("since")?)?,
        }),
        "noise_ack_result" => Some(DataMessage::NoiseAckResult {
            event: parse_event_ref(o.get("event")?)?,
            delivered: o.get("delivered")?.as_bool()?,
            // Absent in frames of an older baby; a present but non-boolean value is malformed.
            nobody_else: match o.get("nobody_else") {
                None => false,
                Some(v) => v.as_bool()?,
            },
        }),
        "noise_claim_ended" => Some(DataMessage::NoiseClaimEnded {
            event: parse_event_ref(o.get("event")?)?,
        }),
        "reopen_join" => Some(DataMessage::ReopenJoin),
        _ => None,
    }
}

/// v3 kinds of the parent pin and the proofs.
fn parse_pairing(o: &Map<String, Value>) -> Option<DataMessage> {
    match kind_of(o)? {
        "parent_pin" => Some(DataMessage::ParentPin {
            secret: serde_json::from_value(o.get("secret")?.clone()).ok()?,
            name: device_name_field(o),
            check: o
                .get("check")
                .and_then(Value::as_str)
                .filter(|c| super::invite::is_check_code(c))
                .map(str::to_owned),
        }),
        "pin_ack" => Some(DataMessage::PinAck {
            name: device_name_field(o),
        }),
        "baby_proof" => Some(DataMessage::BabyProof {
            mac: mac_field(o)?,
            name: device_name_field(o),
        }),
        "parent_proof" => Some(DataMessage::ParentProof {
            mac: mac_field(o)?,
            name: device_name_field(o),
        }),
        "places_full" => Some(DataMessage::PlacesFull { mac: mac_field(o)? }),
        "places_removed" => Some(DataMessage::PlacesRemoved { mac: mac_field(o)? }),
        _ => None,
    }
}

/// The optional `name` of a pairing message, cleaned; absent or not a string means no name.
fn device_name_field(o: &Map<String, Value>) -> String {
    o.get("name")
        .and_then(Value::as_str)
        .map(clean_device_name)
        .unwrap_or_default()
}

/// v3 kinds of the talk-back exchange.
fn parse_talk(o: &Map<String, Value>) -> Option<DataMessage> {
    match kind_of(o)? {
        "talk_request" => Some(DataMessage::TalkRequest {
            id: as_uint(o.get("id")?)?,
        }),
        "talk_grant" => Some(DataMessage::TalkGrant {
            id: as_uint(o.get("id")?)?,
            max_ms: as_uint(o.get("max_ms")?)?,
        }),
        "talk_deny" => Some(DataMessage::TalkDeny {
            id: as_uint(o.get("id")?)?,
            reason: TalkDenyReason::from_fields(o),
        }),
        "talk_end" => Some(DataMessage::TalkEnd {
            id: as_uint(o.get("id")?)?,
            reason: opt_word(o, "reason").flatten(),
        }),
        "talk_playback" => Some(DataMessage::TalkPlayback {
            id: as_uint(o.get("id")?)?,
            result: PlaybackResult::from_word(o.get("result")?.as_str()?)?,
        }),
        _ => None,
    }
}
