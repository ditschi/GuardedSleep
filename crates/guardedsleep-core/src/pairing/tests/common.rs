//! Shared fingerprints and SDPs of the pairing tests.

/// A 32-byte fingerprint as lowercase hex.
pub(super) fn fp_hex(seed: u8) -> String {
    (0..32)
        .map(|i| format!("{:02x}", seed.wrapping_add(i)))
        .collect()
}

/// The same fingerprint in the upper-case colon form of an SDP.
pub(super) fn fp_colon(seed: u8) -> String {
    fp_hex(seed)
        .as_bytes()
        .chunks(2)
        .map(|c| std::str::from_utf8(c).unwrap().to_ascii_uppercase())
        .collect::<Vec<_>>()
        .join(":")
}

/// An SDP with the given lines in the session part.
pub(super) fn sdp_with(lines: &[String]) -> String {
    format!(
        "v=0\r\n{}\r\nm=audio 9 X 1\r\na=sendonly\r\n",
        lines.join("\r\n")
    )
}

/// The `a=fingerprint:sha-256` line of a seed.
pub(super) fn sha256_line(seed: u8) -> String {
    format!("a=fingerprint:sha-256 {}", fp_colon(seed))
}
