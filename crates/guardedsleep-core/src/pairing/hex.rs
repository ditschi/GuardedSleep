//! Lowercase hexadecimal text.

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn hex_digit(c: u8) -> Option<u8> {
    char::from(c).to_digit(16).map(|v| v as u8)
}

/// 32 raw bytes from a normalized lowercase-hex fingerprint.
pub(super) fn fingerprint_bytes(fp: &str) -> Option<[u8; 32]> {
    if fp.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (slot, pair) in out.iter_mut().zip(fp.as_bytes().chunks(2)) {
        if let [hi, lo] = pair {
            *slot = (hex_digit(*hi)? << 4) | hex_digit(*lo)?;
        }
    }
    Some(out)
}
