//! Device names: what the baby unit is willing to show.

use crate::pairing::ParentSecret;
use crate::protocol::{DataMessage, clean_device_name, encode_data_message, parse_data_message};

#[test]
fn device_names_lose_format_bidi_and_separator_characters() {
    // Bidi overrides and isolates, zero-width characters, line and paragraph separators, BOM.
    let hostile = "\u{202E}Pixel\u{200B} 8\u{2066}\u{2069}\u{200F}\u{2028}\u{2029}\u{FEFF}\u{202A}";
    assert_eq!(clean_device_name(hostile), "Pixel 8");
    assert_eq!(
        clean_device_name("\u{202A}\u{202B}\u{202C}\u{202D}\u{202E}"),
        ""
    );
    assert_eq!(clean_device_name("Zoë 日本"), "Zoë 日本");
}

#[test]
fn device_names_lose_control_characters_and_are_cut_at_64_characters() {
    assert_eq!(clean_device_name("  Pixel 8\n"), "Pixel 8");
    assert_eq!(clean_device_name("\u{7}a\u{0}b\u{1b}[31m"), "ab[31m");
    assert_eq!(clean_device_name(&"é".repeat(100)).chars().count(), 64);
    assert_eq!(clean_device_name(""), "");
}

#[test]
fn a_message_carries_the_cleaned_name_whatever_the_sender_put_in() {
    let wire = encode_data_message(&DataMessage::ParentProof {
        mac: "ab".repeat(32),
        name: format!("\u{7}{}", "x".repeat(200)),
    });
    let back = parse_data_message(&wire).unwrap();
    assert!(matches!(back, DataMessage::ParentProof { name, .. } if name == "x".repeat(64)));
}

#[test]
fn the_parent_secret_travels_only_in_parent_pin_and_never_in_debug() {
    let msg = DataMessage::ParentPin {
        secret: ParentSecret {
            bytes: vec![0xab; 32],
        },
        name: "Pixel 8".into(),
    };
    assert!(encode_data_message(&msg).contains(&"ab".repeat(32)));
    assert!(!format!("{msg:?}").contains("abab"));
    for other in [
        DataMessage::PinAck,
        DataMessage::StopNotice,
        DataMessage::ParentProof {
            mac: "cd".repeat(32),
            name: String::new(),
        },
    ] {
        assert!(!encode_data_message(&other).contains(&"ab".repeat(32)));
    }
}
