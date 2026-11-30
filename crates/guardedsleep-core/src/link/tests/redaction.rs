//! `Debug` of inputs and actions never prints the parent secret or a TURN credential.

use super::routing::{InputCase, input_cases};
use crate::link::*;
use crate::mailbox::MailboxKind;
use crate::protocol::IceCandidate;
use crate::talk::TalkLevel;

/// The DataChannel text of a `parent_pin` message that carries `secret`.
fn parent_pin_text(secret: &str) -> String {
    format!(r#"{{"type":"parent_pin","v":3,"secret":"{secret}","name":"x"}}"#)
}

/// `shown` (the `Debug` of a message with a `parent_pin`) hides `secret` and says so.
fn assert_hidden(shown: &str, secret: &str) {
    assert!(!shown.contains(secret), "{shown}");
    assert!(shown.contains("redacted"));
}

#[test]
fn debug_of_the_action_that_sends_the_parent_secret_hides_it() {
    let secret = "ab".repeat(32);
    let pin = LinkAction::SendData {
        attempt: 1,
        text: parent_pin_text(&secret),
    };
    assert_hidden(&format!("{pin:?}"), &secret);
    let other = LinkAction::SendData {
        attempt: 1,
        text: r#"{"type":"ping"}"#.to_owned(),
    };
    assert!(format!("{other:?}").contains("ping"));
}

#[test]
fn debug_of_the_input_that_delivers_the_parent_secret_hides_it() {
    let secret = "ab".repeat(32);
    let pin = LinkInput::AttemptDataMessage {
        attempt: 1,
        text: parent_pin_text(&secret),
    };
    assert_hidden(&format!("{pin:?}"), &secret);
    let other = LinkInput::AttemptDataMessage {
        attempt: 1,
        text: r#"{"type":"ping"}"#.to_owned(),
    };
    assert!(format!("{other:?}").contains("ping"));
    assert!(format!("{:?}", LinkInput::Tick).contains("tick"));
}

#[test]
fn debug_of_an_ice_servers_frame_hides_the_turn_credential() {
    let frame = LinkInput::MailboxFrame {
        id: 0,
        bytes: r#"{"type":"ice_servers","urls":["turn:r.invalid:3478"],"username":"123:u-secret","credential":"c-secret","ttl":600}"#
            .to_owned(),
    };
    let shown = format!("{frame:?}");
    assert!(
        !shown.contains("c-secret") && !shown.contains("u-secret"),
        "{shown}"
    );
    assert!(shown.contains("redacted") && shown.contains("turn:r.invalid:3478"));
    let other = LinkInput::MailboxFrame {
        id: 0,
        bytes: r#"{"type":"members"}"#.to_owned(),
    };
    assert!(format!("{other:?}").contains("members"));
}

/// The mailbox actions and the event carrier, named like `Debug` prints them.
fn transport_actions() -> Vec<(&'static str, LinkAction)> {
    vec![
        (
            "OpenMailbox",
            LinkAction::OpenMailbox {
                id: 0,
                kind: MailboxKind::Relay,
                url: "wss://relay.test".into(),
            },
        ),
        (
            "MailboxSend",
            LinkAction::MailboxSend {
                id: 0,
                frame: "sealed".into(),
            },
        ),
        ("CloseMailbox", LinkAction::CloseMailbox { id: 0 }),
        (
            "Emit",
            LinkAction::Emit {
                event: LinkEvent::PeerStopped,
            },
        ),
    ]
}

/// The actions of the live attempt.
fn attempt_actions() -> Vec<(&'static str, LinkAction)> {
    vec![
        (
            "CreateAttempt",
            LinkAction::CreateAttempt {
                attempt: 1,
                offerer: true,
                ice_servers: Vec::new(),
            },
        ),
        ("CloseAttempt", LinkAction::CloseAttempt { attempt: 1 }),
        ("CreateOffer", LinkAction::CreateOffer { attempt: 1 }),
        (
            "SetRemoteDescription",
            LinkAction::SetRemoteDescription {
                attempt: 1,
                sdp_type: "offer".into(),
                sdp: "v=0".into(),
            },
        ),
        ("CreateAnswer", LinkAction::CreateAnswer { attempt: 1 }),
        (
            "AddIceCandidate",
            LinkAction::AddIceCandidate {
                attempt: 1,
                candidate: IceCandidate {
                    candidate: "candidate:1".into(),
                    sdp_mid: None,
                    sdp_m_line_index: None,
                },
            },
        ),
        (
            "SendData",
            LinkAction::SendData {
                attempt: 1,
                text: r#"{"type":"ping"}"#.into(),
            },
        ),
    ]
}

/// The actions on the microphone, the quiet mode and the talk-back audio.
fn device_actions() -> Vec<(&'static str, LinkAction)> {
    let level = TalkLevel::new(70);
    vec![
        ("SetMicEnabled", LinkAction::SetMicEnabled { enabled: true }),
        ("ApplyQuiet", LinkAction::ApplyQuiet),
        (
            "SendProbeTone",
            LinkAction::SendProbeTone { duration_ms: 500 },
        ),
        (
            "SetTalkMic",
            LinkAction::SetTalkMic {
                attempt: 1,
                enabled: true,
            },
        ),
        (
            "SetPlaybackDucked",
            LinkAction::SetPlaybackDucked {
                attempt: 1,
                ducked: true,
            },
        ),
        (
            "PlayTalkChime",
            LinkAction::PlayTalkChime { attempt: 1, level },
        ),
        (
            "SetTalkPlayback",
            LinkAction::SetTalkPlayback {
                attempt: 1,
                enabled: true,
                level,
                fade_in_ms: 200,
                until_ms: 9_000,
            },
        ),
    ]
}

/// One sample of every `LinkAction` variant.
fn action_cases() -> Vec<(&'static str, LinkAction)> {
    [transport_actions(), attempt_actions(), device_actions()].concat()
}

/// The `Debug` printer that prints `action`, as `redact.rs` groups them. No wildcard: a new
/// action fails to compile here, which is the reminder to print it and to add a sample above.
fn printer_of(action: &LinkAction) -> &'static str {
    match action {
        LinkAction::OpenMailbox { .. }
        | LinkAction::MailboxSend { .. }
        | LinkAction::CloseMailbox { .. }
        | LinkAction::Emit { .. } => "fmt_transport",
        LinkAction::CreateAttempt { .. }
        | LinkAction::CloseAttempt { .. }
        | LinkAction::CreateOffer { .. }
        | LinkAction::SetRemoteDescription { .. }
        | LinkAction::CreateAnswer { .. }
        | LinkAction::AddIceCandidate { .. }
        | LinkAction::SendData { .. } => "fmt_attempt",
        LinkAction::SetMicEnabled { .. }
        | LinkAction::ApplyQuiet
        | LinkAction::SendProbeTone { .. }
        | LinkAction::SetTalkMic { .. }
        | LinkAction::SetPlaybackDucked { .. }
        | LinkAction::PlayTalkChime { .. }
        | LinkAction::SetTalkPlayback { .. } => "fmt_device",
    }
}

#[test]
fn debug_of_every_action_names_its_variant() {
    for (name, action) in action_cases() {
        let shown = format!("{action:?}");
        let printer = printer_of(&action);
        assert!(shown.starts_with(name), "{printer} printed {shown:?}");
    }
}

#[test]
fn debug_of_every_input_names_its_variant() {
    for InputCase { name, input } in input_cases() {
        let shown = format!("{input:?}");
        assert!(shown.contains(&format!(r#""type":"{name}""#)), "{shown}");
    }
}
