//! The invite document: size, whitespace, expiry, version, key and cut-off text.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use super::common::*;
use crate::invite::{InviteError, MAX_INVITE_BYTES};

// spec: pairing/invite-over-the-size-limit
#[test]
fn size_limit_is_300_bytes_trimmed() {
    // Pad the host to land on the limit; labels stay at most 50 characters (valid DNS name).
    let pad = |len: usize| -> String {
        (0..len)
            .map(|i| if (i + 1) % 51 == 0 { '.' } else { 'a' })
            .collect()
    };
    let make = |len: usize| {
        let host = format!("{}.example", pad(len));
        Document {
            mailboxes: format!(r#"["r:{host}"]"#),
            ..Document::valid()
        }
        .text()
    };
    let base = make(1).len();
    let at_limit = make(1 + MAX_INVITE_BYTES - base);
    assert_eq!(at_limit.len(), MAX_INVITE_BYTES);
    assert!(parse(&at_limit).is_ok());
    assert!(parse(&format!("  {at_limit}\n")).is_ok());
    let over = make(2 + MAX_INVITE_BYTES - base);
    assert_eq!(over.len(), MAX_INVITE_BYTES + 1);
    assert_eq!(parse(&over), Err(InviteError::NotOurCode));
}

#[test]
fn surrounding_whitespace_is_ignored() {
    assert!(parse(&format!("  \n{}\n ", Document::expiring_at(NOW + 5).text())).is_ok());
}

// spec: pairing/expiry-boundary
// spec: pairing/code-expires
#[test]
fn expiry_boundary() {
    assert!(parse(&Document::expiring_at(NOW + 1).text()).is_ok());
    assert_eq!(
        parse(&Document::expiring_at(NOW).text()),
        Err(InviteError::Expired)
    );
    assert_eq!(
        parse(&Document::expiring_at(NOW - 1).text()),
        Err(InviteError::Expired)
    );
}

#[test]
fn rejects_other_versions_including_v3() {
    let t = Document {
        version: "2".into(),
        mailboxes: r#"["r:h.example"]"#.into(),
        ..Document::valid()
    }
    .text();
    assert_eq!(parse(&t), Err(InviteError::NotOurCode));
    let t = Document {
        version: r#""4""#.into(),
        mailboxes: r#"["r:h.example"]"#.into(),
        ..Document::valid()
    }
    .text();
    assert_eq!(parse(&t), Err(InviteError::NotOurCode));
    let v3 = format!(
        r#"{{"v":3,"k":"{}","s":["wss://h.example"],"x":4000000000}}"#,
        good_key()
    );
    assert_eq!(parse(&v3), Err(InviteError::NotOurCode));
    let v3_with_m = Document {
        version: "3".into(),
        mailboxes: r#"["r:h.example"]"#.into(),
        ..Document::valid()
    }
    .text();
    assert_eq!(parse(&v3_with_m), Err(InviteError::NotOurCode));
}

#[test]
fn rejects_bad_key() {
    let short = URL_SAFE_NO_PAD.encode([0u8; 16]);
    let long = URL_SAFE_NO_PAD.encode([0u8; 33]);
    let padded = format!("{}=", good_key());
    for k in [short, long, padded, "not base64!".into(), String::new()] {
        let t = Document {
            key: k.clone(),
            mailboxes: r#"["r:h.example"]"#.into(),
            ..Document::valid()
        }
        .text();
        assert_eq!(parse(&t), Err(InviteError::NotOurCode), "{k}");
    }
}

#[test]
fn rejects_missing_or_bad_expiry() {
    for x in ["0", "-5", "1.5", r#""4000000000""#, "null"] {
        let t = Document {
            mailboxes: r#"["r:h.example"]"#.into(),
            expiry: x.into(),
            ..Document::valid()
        }
        .text();
        assert_eq!(parse(&t), Err(InviteError::NotOurCode), "{x}");
    }
    let no_x = format!(r#"{{"v":4,"k":"{}","m":["r:h.example"]}}"#, good_key());
    assert_eq!(parse(&no_x), Err(InviteError::NotOurCode));
}

// spec: pairing/cut-off-paste
#[test]
fn cut_off_json_is_incomplete() {
    let t = Document::expiring_at(NOW + 5).text();
    assert_eq!(parse(&t[..t.len() - 10]), Err(InviteError::IncompletePaste));
    assert_eq!(parse("   "), Err(InviteError::IncompletePaste));
    assert_eq!(parse(""), Err(InviteError::IncompletePaste));
}

// spec: pairing/foreign-qr-code
#[test]
fn other_text_is_not_our_code() {
    for t in [
        "https://example.com",
        "[1,2",
        "[1,2]",
        "42",
        "null",
        r#"{"v":1,"r":"room","s":"ws://x","k":"abc"}"#,
    ] {
        assert_eq!(parse(t), Err(InviteError::NotOurCode), "{t}");
    }
}

#[test]
fn debug_does_not_reveal_the_key() {
    let inv = parse(&Document::expiring_at(NOW + 5).text()).unwrap();
    let dbg = format!("{inv:?}");
    assert!(!dbg.contains(&good_key()));
    assert!(!dbg.contains("[0, 1, 2"));
}

// spec: pairing/empty-paste
#[test]
fn empty_or_whitespace_only_text_is_an_incomplete_paste() {
    for text in ["", " ", "   \n\t "] {
        assert_eq!(parse(text), Err(InviteError::IncompletePaste), "{text:?}");
    }
}

// spec: pairing/unknown-field
#[test]
fn an_unknown_field_is_ignored() {
    let plain = Document::valid().text();
    let with_extra = plain.replacen('{', r#"{"z":1,"#, 1);
    assert_ne!(plain, with_extra);
    let a = parse(&plain).unwrap();
    let b = parse(&with_extra).unwrap();
    assert_eq!(a.psk().as_slice(), b.psk().as_slice());
    assert_eq!(a.mailboxes, b.mailboxes);
    assert_eq!(a.expires_at_epoch_s, b.expires_at_epoch_s);
}
