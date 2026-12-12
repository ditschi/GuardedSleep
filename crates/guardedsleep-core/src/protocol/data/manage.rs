//! Encoding and parsing of the manage-places messages (`parent-manager-role`).

use serde_json::{Map, Value, json};

use super::DataMessage;
use super::encode::message_with;
use crate::protocol::device_name::clean_device_name;
use crate::protocol::fields::as_uint;
use crate::protocol::manage_wire::{MAX_MANAGED_PLACES, ManageOutcome, ManagedPlace};
use crate::protocol::words::WireWord;

pub(super) fn manage_fields(m: &DataMessage) -> Option<Map<String, Value>> {
    match m {
        DataMessage::ManageListRequest => Some(message_with("manage_list", [])),
        DataMessage::ManagePlaces {
            places,
            connected,
            changes_left,
        } => Some(message_with(
            "manage_places",
            [
                (
                    "places",
                    Some(Value::Array(places.iter().map(place_json).collect())),
                ),
                ("connected", Some((*connected).into())),
                ("changes_left", Some((*changes_left).into())),
            ],
        )),
        DataMessage::ManageRemove { id } => {
            Some(message_with("manage_remove", [("id", Some((*id).into()))]))
        }
        DataMessage::ManageResult { id, outcome } => Some(message_with(
            "manage_result",
            [
                ("id", Some((*id).into())),
                ("outcome", Some(outcome.word().into())),
            ],
        )),
        _ => None,
    }
}

fn place_json(p: &ManagedPlace) -> Value {
    json!({
        "id": p.id,
        "name": clean_device_name(&p.name),
        "connected": p.connected,
        "manager": p.manager,
        "you": p.you,
        "removable": p.removable,
    })
}

pub(super) fn parse_manage(kind: &str, o: &Map<String, Value>) -> Option<DataMessage> {
    match kind {
        "manage_list" => Some(DataMessage::ManageListRequest),
        "manage_places" => {
            let list = o.get("places")?.as_array()?;
            if list.len() > MAX_MANAGED_PLACES {
                return None;
            }
            Some(DataMessage::ManagePlaces {
                places: list.iter().map(parse_place).collect::<Option<_>>()?,
                connected: small(o, "connected")?,
                changes_left: small(o, "changes_left")?,
            })
        }
        "manage_remove" => Some(DataMessage::ManageRemove { id: id_of(o)? }),
        "manage_result" => Some(DataMessage::ManageResult {
            id: id_of(o)?,
            outcome: ManageOutcome::from_word(o.get("outcome")?.as_str()?)?,
        }),
        _ => None,
    }
}

fn id_of(o: &Map<String, Value>) -> Option<u32> {
    u32::try_from(as_uint(o.get("id")?)?).ok()
}

fn small(o: &Map<String, Value>, key: &str) -> Option<u8> {
    u8::try_from(as_uint(o.get(key)?)?).ok()
}

fn parse_place(v: &Value) -> Option<ManagedPlace> {
    let o = v.as_object()?;
    Some(ManagedPlace {
        id: id_of(o)?,
        name: o
            .get("name")
            .and_then(Value::as_str)
            .map(clean_device_name)
            .unwrap_or_default(),
        connected: o.get("connected")?.as_bool()?,
        manager: o.get("manager")?.as_bool()?,
        you: o.get("you")?.as_bool()?,
        removable: o.get("removable")?.as_bool()?,
    })
}

#[cfg(test)]
#[path = "manage_tests.rs"]
mod tests;
