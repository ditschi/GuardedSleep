//! `Debug` of inputs and actions never prints the parent secret or a TURN credential.

use crate::link::*;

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
