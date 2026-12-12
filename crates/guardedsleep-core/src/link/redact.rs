//! `Debug` of the input and action surface, written by hand: a derived one would print the parent
//! secret (the `parent_pin` message) or a TURN credential (the `ice_servers` frame) into whatever
//! logs a `{:?}` (found by the log canary, AGENTS.md section 7.6).

use std::fmt;

use serde_json::Value;

use super::LinkAction;
use super::LinkInput;

/// What a `Debug` prints instead of a `parent_pin` message.
pub const PARENT_PIN_REDACTED: &str = "<parent_pin redacted>";

/// What a `Debug` prints instead of a TURN user name or credential.
const CREDENTIAL_REDACTED: &str = "<redacted>";

/// True for the DataChannel text of a `parent_pin` message (it carries the parent secret). One
/// test for both `Debug` impls and for the log canary of the simulation, so what is redacted and
/// what the canary treats as the pin message cannot drift apart.
pub fn carries_parent_pin(text: &str) -> bool {
    text.contains("\"parent_pin\"")
}

/// What a `Debug` prints instead of a `pin_ack` or `baby_proof` message (they carry the baby's
/// device name, display data that must reach no log).
pub const BABY_NAME_REDACTED: &str = "<pairing message redacted>";

/// The replacement a `Debug` prints for a DataChannel text, if it must not show it.
fn redacted_text(text: &str) -> Option<&'static str> {
    if carries_parent_pin(text) {
        Some(PARENT_PIN_REDACTED)
    } else if ["\"pin_ack\"", "\"baby_proof\"", "\"invite_offer\""]
        .iter()
        .any(|t| text.contains(t))
    {
        Some(BABY_NAME_REDACTED)
    } else {
        None
    }
}

// Prints the serialized form, with the secret-carrying text redacted: the baby receives the
// parent secret as the text of an `AttemptDataMessage`, and the TURN credential arrives in a
// `MailboxFrame`.
impl fmt::Debug for LinkInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The frames are the parent's surroundings: never printed, not even as digits.
        if let LinkInput::AmbientFrames { .. } = self {
            return f.write_str("AmbientFrames(<redacted>)");
        }
        let Ok(mut value) = serde_json::to_value(self) else {
            return f.write_str("LinkInput(<unprintable>)");
        };
        match self {
            LinkInput::AttemptDataMessage { .. } => redact_parent_pin(&mut value, self),
            LinkInput::MailboxFrame { .. } => redact_turn_credential(&mut value, self),
            _ => {}
        }
        write!(f, "{value}")
    }
}

/// Replaces the `text` of the serialized input `value` when it is a `parent_pin`.
fn redact_parent_pin(value: &mut Value, input: &LinkInput) {
    let LinkInput::AttemptDataMessage { text, .. } = input else {
        return;
    };
    let Some(shown) = redacted_text(text) else {
        return;
    };
    if let Some(slot) = value.get_mut("text") {
        *slot = Value::from(shown);
    }
}

/// An `ice_servers` frame carries the TURN credential (design section 7: never logged): the
/// serialized input `value` shows the frame with user name and credential replaced.
fn redact_turn_credential(value: &mut Value, input: &LinkInput) {
    let LinkInput::MailboxFrame { bytes, .. } = input else {
        return;
    };
    let Ok(mut frame) = serde_json::from_str::<Value>(bytes) else {
        return;
    };
    if frame.get("type").and_then(Value::as_str) != Some("ice_servers") {
        return;
    }
    let Some(fields) = frame.as_object_mut() else {
        return;
    };
    for name in ["username", "credential"] {
        if let Some(field) = fields.get_mut(name) {
            *field = Value::from(CREDENTIAL_REDACTED);
        }
    }
    if let Some(slot) = value.get_mut("bytes") {
        *slot = Value::from(frame.to_string());
    }
}

/// One variant printed like a derived `Debug` would.
fn variant(
    f: &mut fmt::Formatter<'_>,
    name: &str,
    fields: &[(&str, &dyn fmt::Debug)],
) -> fmt::Result {
    let mut shown = f.debug_struct(name);
    for (field, value) in fields {
        shown.field(field, value);
    }
    shown.finish()
}

// The one action that carries the parent secret (`parent_pin`) never prints it. The variants are
// printed in three groups, each a short table.
impl fmt::Debug for LinkAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.printer() {
            Printer::Transport => fmt_transport(self, f),
            Printer::Attempt => fmt_attempt(self, f),
            Printer::Microphone => self.fmt_microphone(f),
            Printer::Device => fmt_device(self, f),
        }
    }
}

/// The group printer of an action.
enum Printer {
    Transport,
    Attempt,
    Microphone,
    Device,
}

impl LinkAction {
    /// The printer of this action. No wildcard: a new action fails to compile here, which is the
    /// reminder to print it.
    fn printer(&self) -> Printer {
        match self {
            LinkAction::OpenMailbox { .. }
            | LinkAction::MailboxSend { .. }
            | LinkAction::CloseMailbox { .. }
            | LinkAction::Emit { .. }
            | LinkAction::Output { .. } => Printer::Transport,
            LinkAction::CreateAttempt { .. }
            | LinkAction::CloseAttempt { .. }
            | LinkAction::CreateOffer { .. }
            | LinkAction::SetRemoteDescription { .. }
            | LinkAction::CreateAnswer { .. }
            | LinkAction::AddIceCandidate { .. }
            | LinkAction::SendData { .. } => Printer::Attempt,
            LinkAction::SetMicEnabled { .. }
            | LinkAction::MeasureAmbient { .. }
            | LinkAction::ProbeTone { .. } => Printer::Microphone,
            LinkAction::ApplyQuiet
            | LinkAction::PersistConnected
            | LinkAction::ClearResume
            | LinkAction::SetTalkMic { .. }
            | LinkAction::SetPlaybackDucked { .. }
            | LinkAction::PlayTalkChime { .. }
            | LinkAction::SetTalkPlayback { .. } => Printer::Device,
        }
    }
}

/// The mailbox actions and the event carrier.
fn fmt_transport(action: &LinkAction, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match action {
        LinkAction::OpenMailbox { id, kind, url } => variant(
            f,
            "OpenMailbox",
            &[("id", id), ("kind", kind), ("url", url)],
        ),
        LinkAction::MailboxSend { id, frame } => {
            variant(f, "MailboxSend", &[("id", id), ("frame", frame)])
        }
        LinkAction::CloseMailbox { id } => variant(f, "CloseMailbox", &[("id", id)]),
        LinkAction::Emit { event } => variant(f, "Emit", &[("event", event)]),
        _ => Ok(()),
    }
}

/// `SendData`, with the text redacted when it carries the parent secret or the baby name.
fn fmt_send_data(action: &LinkAction, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let LinkAction::SendData { attempt, text } = action else {
        return Ok(());
    };
    let replacement = redacted_text(text);
    let shown: &dyn fmt::Debug = match &replacement {
        Some(replaced) => replaced,
        None => text,
    };
    variant(f, "SendData", &[("attempt", attempt), ("text", shown)])
}

/// The actions of the one live attempt.
fn fmt_attempt(action: &LinkAction, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match action {
        LinkAction::CreateAttempt {
            attempt,
            offerer,
            ice_servers,
        } => variant(
            f,
            "CreateAttempt",
            &[
                ("attempt", attempt),
                ("offerer", offerer),
                ("ice_servers", ice_servers),
            ],
        ),
        LinkAction::CloseAttempt { attempt } => variant(f, "CloseAttempt", &[("attempt", attempt)]),
        LinkAction::CreateOffer { attempt } => variant(f, "CreateOffer", &[("attempt", attempt)]),
        LinkAction::CreateAnswer { attempt } => variant(f, "CreateAnswer", &[("attempt", attempt)]),
        LinkAction::SetRemoteDescription {
            attempt,
            sdp_type,
            sdp,
        } => variant(
            f,
            "SetRemoteDescription",
            &[("attempt", attempt), ("sdp_type", sdp_type), ("sdp", sdp)],
        ),
        LinkAction::AddIceCandidate { attempt, candidate } => variant(
            f,
            "AddIceCandidate",
            &[("attempt", attempt), ("candidate", candidate)],
        ),
        LinkAction::SendData { .. } => fmt_send_data(action, f),
        _ => Ok(()),
    }
}

impl LinkAction {
    /// The actions on the phone's microphone.
    fn fmt_microphone(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LinkAction::SetMicEnabled { enabled } => {
                variant(f, "SetMicEnabled", &[("enabled", enabled)])
            }
            LinkAction::MeasureAmbient { window_ms } => {
                variant(f, "MeasureAmbient", &[("window_ms", window_ms)])
            }
            LinkAction::ProbeTone { hz, ms, rms } => {
                variant(f, "ProbeTone", &[("hz", hz), ("ms", ms), ("rms", rms)])
            }
            _ => Ok(()),
        }
    }
}

/// The actions on the quiet mode and the talk-back audio.
fn fmt_device(action: &LinkAction, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match action {
        LinkAction::ApplyQuiet => variant(f, "ApplyQuiet", &[]),
        LinkAction::PersistConnected => variant(f, "PersistConnected", &[]),
        LinkAction::ClearResume => variant(f, "ClearResume", &[]),
        LinkAction::SetTalkMic { attempt, enabled } => variant(
            f,
            "SetTalkMic",
            &[("attempt", attempt), ("enabled", enabled)],
        ),
        LinkAction::SetPlaybackDucked { attempt, ducked } => variant(
            f,
            "SetPlaybackDucked",
            &[("attempt", attempt), ("ducked", ducked)],
        ),
        LinkAction::PlayTalkChime { attempt, level } => variant(
            f,
            "PlayTalkChime",
            &[("attempt", attempt), ("level", level)],
        ),
        LinkAction::SetTalkPlayback {
            attempt,
            enabled,
            level,
            fade_in_ms,
            until_ms,
        } => variant(
            f,
            "SetTalkPlayback",
            &[
                ("attempt", attempt),
                ("enabled", enabled),
                ("level", level),
                ("fade_in_ms", fade_in_ms),
                ("until_ms", until_ms),
            ],
        ),
        _ => Ok(()),
    }
}
