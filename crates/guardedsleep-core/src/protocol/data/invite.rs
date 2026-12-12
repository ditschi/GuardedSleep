//! Encoding and parsing of the invite messages (`parent-invites-parent`).

use serde_json::{Map, Value};

use super::DataMessage;
use super::encode::message_with;
use crate::invite::MAX_INVITE_BYTES;
use crate::protocol::device_name::clean_device_name;
use crate::protocol::invite_wire::{InviteRefusal, InviteText};
use crate::protocol::words::WireWord;

/// The check code the joining device shows: exactly four ASCII digits.
pub const CHECK_CODE_LEN: usize = 4;

pub(super) fn invite_fields(m: &DataMessage) -> Option<Map<String, Value>> {
    match m {
        DataMessage::InviteRequest => Some(message_with("invite_request", [])),
        DataMessage::InviteOffer { invite } => Some(message_with(
            "invite_offer",
            [("invite", Some(invite.0.as_str().into()))],
        )),
        DataMessage::InviteRefused { reason } => Some(message_with(
            "invite_refused",
            [("reason", Some(reason.word().into()))],
        )),
        DataMessage::InviteCancel => Some(message_with("invite_cancel", [])),
        DataMessage::InviteDeclined => Some(message_with("invite_declined", [])),
        DataMessage::InviteJoined { device_name, check } => Some(message_with(
            "invite_joined",
            [
                ("device_name", Some(clean_device_name(device_name).into())),
                ("check", Some(check.as_str().into())),
            ],
        )),
        DataMessage::InviteConfirm { accept } => Some(message_with(
            "invite_confirm",
            [("accept", Some((*accept).into()))],
        )),
        _ => None,
    }
}

pub(super) fn parse_invite(kind: &str, o: &Map<String, Value>) -> Option<DataMessage> {
    match kind {
        "invite_request" => Some(DataMessage::InviteRequest),
        "invite_offer" => {
            let invite = o.get("invite")?.as_str()?;
            (!invite.is_empty() && invite.len() <= MAX_INVITE_BYTES).then(|| {
                DataMessage::InviteOffer {
                    invite: InviteText(invite.to_owned()),
                }
            })
        }
        "invite_refused" => Some(DataMessage::InviteRefused {
            reason: InviteRefusal::from_word(o.get("reason")?.as_str()?)?,
        }),
        "invite_cancel" => Some(DataMessage::InviteCancel),
        "invite_declined" => Some(DataMessage::InviteDeclined),
        "invite_joined" => {
            let device_name = clean_device_name(o.get("device_name")?.as_str()?);
            let check = o.get("check")?.as_str()?;
            is_check_code(check).then(|| DataMessage::InviteJoined {
                device_name,
                check: check.to_owned(),
            })
        }
        "invite_confirm" => Some(DataMessage::InviteConfirm {
            accept: o.get("accept")?.as_bool()?,
        }),
        _ => None,
    }
}

/// Four ASCII digits; anything else is dropped.
pub(crate) fn is_check_code(s: &str) -> bool {
    s.len() == CHECK_CODE_LEN && s.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
#[path = "invite_tests.rs"]
mod tests;
