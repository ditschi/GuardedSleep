//! The colon form of a fingerprint.

use crate::testing::colon_fingerprint;

#[test]
fn a_hex_fingerprint_becomes_upper_case_pairs_joined_by_colons() {
    assert_eq!(colon_fingerprint("00ff1aab"), "00:FF:1A:AB");
    assert_eq!(colon_fingerprint(""), "");
    assert_eq!(colon_fingerprint("ab"), "AB");
}

#[test]
fn a_sha256_fingerprint_has_32_groups() {
    let hex: String = (0..32).map(|i| format!("{:02x}", i * 7)).collect();
    let colon = colon_fingerprint(&hex);
    assert_eq!(colon.split(':').count(), 32);
    assert_eq!(colon.replace(':', "").to_lowercase(), hex);
    assert_eq!(colon, colon.to_uppercase());
}
