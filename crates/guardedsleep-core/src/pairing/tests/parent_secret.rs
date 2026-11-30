//! The parent secret: its JSON form and its redaction.

use crate::pairing::ParentSecret;

#[test]
fn a_parent_secret_is_64_hex_characters_in_json() {
    let secret = ParentSecret {
        bytes: (0..32).collect(),
    };
    let json = serde_json::to_string(&secret).unwrap();
    assert_eq!(json.len(), 66);
    assert_eq!(serde_json::from_str::<ParentSecret>(&json).unwrap(), secret);
}

#[test]
fn a_parent_secret_is_redacted_in_debug() {
    let secret = ParentSecret {
        bytes: (0..32).collect(),
    };
    let text = format!("{secret:?}");
    assert!(!text.contains("0001"), "{text}");
}

#[test]
fn anything_but_64_hex_characters_is_refused() {
    for bad in [
        "\"00\"",
        "\"zz\"",
        &format!("\"{}\"", "0".repeat(63)),
        &format!("\"{}\"", "0".repeat(66)),
    ] {
        assert!(serde_json::from_str::<ParentSecret>(bad).is_err(), "{bad}");
    }
}
