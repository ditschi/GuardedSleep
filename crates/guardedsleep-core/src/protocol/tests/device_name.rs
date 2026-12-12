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
        check: None,
    };
    assert!(encode_data_message(&msg).contains(&"ab".repeat(32)));
    assert!(!format!("{msg:?}").contains("abab"));
    for other in [
        DataMessage::PinAck {
            name: String::new(),
        },
        DataMessage::StopNotice,
        DataMessage::ParentProof {
            mac: "cd".repeat(32),
            name: String::new(),
        },
    ] {
        assert!(!encode_data_message(&other).contains(&"ab".repeat(32)));
    }
}

// spec: pairing/baby-device-with-a-name
#[test]
fn pin_ack_and_baby_proof_carry_the_cleaned_name() {
    let ack = encode_data_message(&DataMessage::PinAck {
        name: "Nursery".into(),
    });
    assert!(ack.contains(r#""name":"Nursery""#), "{ack}");
    assert_eq!(
        parse_data_message(&ack),
        Some(DataMessage::PinAck {
            name: "Nursery".into()
        })
    );
    let proof = encode_data_message(&DataMessage::BabyProof {
        mac: "ab".repeat(32),
        name: "Nursery".into(),
    });
    assert!(proof.contains(r#""name":"Nursery""#), "{proof}");
    assert!(matches!(
        parse_data_message(&proof),
        Some(DataMessage::BabyProof { name, .. }) if name == "Nursery"
    ));
}

#[test]
fn a_baby_name_is_cleaned_on_both_sides_and_never_rejects_the_message() {
    let dirty = format!("\u{7}\u{202E}  Baby\n{}", "x".repeat(200));
    let want = format!("Baby{}", "x".repeat(60));
    let ack = encode_data_message(&DataMessage::PinAck {
        name: dirty.clone(),
    });
    assert!(matches!(
        parse_data_message(&ack),
        Some(DataMessage::PinAck { name }) if name == want
    ));
    let raw = serde_json::json!({
        "type": "baby_proof", "v": 3, "mac": "ab".repeat(32), "name": dirty,
    })
    .to_string();
    assert!(matches!(
        parse_data_message(&raw),
        Some(DataMessage::BabyProof { name, .. }) if name == want
    ));
}

// spec: pairing/baby-device-without-a-name
// spec: pairing/old-baby-device-without-the-field
#[test]
fn an_absent_empty_or_non_text_name_means_none() {
    assert_eq!(
        parse_data_message(r#"{"type":"pin_ack","v":3}"#),
        Some(DataMessage::PinAck {
            name: String::new()
        })
    );
    assert_eq!(
        parse_data_message(r#"{"type":"pin_ack","v":3,"name":""}"#),
        Some(DataMessage::PinAck {
            name: String::new()
        })
    );
    assert_eq!(
        parse_data_message(r#"{"type":"pin_ack","v":3,"name":7}"#),
        Some(DataMessage::PinAck {
            name: String::new()
        })
    );
    let raw = format!(
        r#"{{"type":"baby_proof","v":3,"mac":"{}"}}"#,
        "ab".repeat(32)
    );
    assert!(matches!(
        parse_data_message(&raw),
        Some(DataMessage::BabyProof { name, .. }) if name.is_empty()
    ));
}
