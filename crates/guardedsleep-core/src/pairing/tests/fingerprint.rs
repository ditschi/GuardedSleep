//! Extracting and normalizing DTLS fingerprints.

use proptest::prelude::*;

use super::common::*;
use crate::pairing::{
    extract_sha256_fingerprint, extract_sha256_fingerprint_v2_legacy, normalize_dtls_fingerprint,
};

#[test]
fn fingerprint_is_normalized() {
    let sdp = sdp_with(&[sha256_line(1)]);
    assert_eq!(extract_sha256_fingerprint(&sdp), Some(fp_hex(1)));
    assert_eq!(extract_sha256_fingerprint("v=0\r\n"), None);
}

#[test]
fn lf_only_upper_case_algorithm_and_both_levels_with_the_same_value_are_fine() {
    let lf = format!(
        "v=0\na=fingerprint:SHA-256 {c}\nm=audio 9 X 1\na=fingerprint:sha-256 {c}\n",
        c = fp_colon(1)
    );
    assert_eq!(extract_sha256_fingerprint(&lf), Some(fp_hex(1)));
}

// spec: pairing/fingerprint-hidden-in-another-line
#[test]
fn a_fingerprint_hidden_in_another_line_is_ignored() {
    // The v2 extractor read the value inside `s=`, while DTLS authenticates the real line.
    let sdp = format!(
        "v=0\r\ns=a=fingerprint:sha-256 {}\r\nm=audio 9 X 1\r\na=fingerprint:sha-256 {}\r\n",
        fp_colon(1),
        fp_colon(2)
    );
    assert_eq!(extract_sha256_fingerprint(&sdp), Some(fp_hex(2)));
    assert_eq!(
        extract_sha256_fingerprint_v2_legacy(&sdp),
        Some(fp_hex(1)),
        "the legacy extractor is the one that is fooled"
    );
}

// spec: pairing/only-a-hidden-fingerprint
#[test]
fn a_hidden_or_indented_fingerprint_alone_is_invalid() {
    let only_hidden = format!("v=0\r\ns=x a=fingerprint:sha-256 {}\r\n", fp_colon(1));
    assert_eq!(extract_sha256_fingerprint(&only_hidden), None);
    let indented = format!("v=0\r\n {}\r\n", sha256_line(1));
    assert_eq!(extract_sha256_fingerprint(&indented), None);
}

#[test]
fn two_different_fingerprints_are_invalid_but_repeats_are_fine() {
    let different = sdp_with(&[sha256_line(1), sha256_line(2)]);
    assert_eq!(extract_sha256_fingerprint(&different), None);
    let same = sdp_with(&[sha256_line(1), sha256_line(1).to_ascii_lowercase()]);
    assert_eq!(extract_sha256_fingerprint(&same), Some(fp_hex(1)));
}

const SHA1_LINE: &str =
    "a=fingerprint:sha-1 AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD";

#[test]
fn only_sha256_lines_count() {
    let mixed = sdp_with(&[SHA1_LINE.to_owned(), sha256_line(3)]);
    assert_eq!(extract_sha256_fingerprint(&mixed), Some(fp_hex(3)));
    let only_sha1 = sdp_with(&[SHA1_LINE.to_owned()]);
    assert_eq!(extract_sha256_fingerprint(&only_sha1), None);
}

#[test]
fn sha256_lines_must_be_single_whatever_else_is_there() {
    let sha1_and_two = sdp_with(&[SHA1_LINE.to_owned(), sha256_line(3), sha256_line(4)]);
    assert_eq!(extract_sha256_fingerprint(&sha1_and_two), None);
}

#[test]
fn malformed_fingerprints_are_invalid() {
    for bad in [
        "a=fingerprint:sha-256 AA:BB".to_owned(),
        "a=fingerprint:sha-256 ".to_owned(),
        "a=fingerprint:sha-256".to_owned(),
        "a=fingerprint:".to_owned(),
        format!("a=fingerprint:sha-256 {}:00", fp_colon(1)),
        format!("a=fingerprint:sha-256 {}", fp_hex(1)),
        format!("a=fingerprint:sha-256 {}", fp_colon(1).replace("0", "g")),
        format!("a=fingerprint: sha-256 {}", fp_colon(1)),
    ] {
        assert_eq!(
            extract_sha256_fingerprint(&sdp_with(std::slice::from_ref(&bad))),
            None,
            "{bad}"
        );
    }
}

#[test]
fn dtls_fingerprint_reports_are_normalized() {
    assert_eq!(normalize_dtls_fingerprint(&fp_colon(5)), Some(fp_hex(5)));
    assert_eq!(normalize_dtls_fingerprint(&fp_hex(5)), Some(fp_hex(5)));
    assert_eq!(
        normalize_dtls_fingerprint(&fp_hex(5).to_ascii_uppercase()),
        Some(fp_hex(5))
    );
    assert_eq!(normalize_dtls_fingerprint("AA:BB"), None);
    assert_eq!(normalize_dtls_fingerprint(""), None);
    assert_eq!(normalize_dtls_fingerprint(&"zz".repeat(32)), None);
}

proptest! {
    #[test]
    fn fingerprint_parser_never_panics(s in ".{0,400}") {
        if let Some(fp) = extract_sha256_fingerprint(&s) {
            prop_assert_eq!(fp.len(), 64);
            prop_assert!(fp.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
        }
        let _ = extract_sha256_fingerprint_v2_legacy(&s);
        let _ = normalize_dtls_fingerprint(&s);
    }
}
