//! Lower-case hexadecimal text of the vectors.

pub(super) fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn from_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    text.as_bytes()
        .chunks(2)
        .map(|pair| {
            let digit = |c: &u8| char::from(*c).to_digit(16).map(|v| v as u8);
            match pair {
                [hi, lo] => Some((digit(hi)? << 4) | digit(lo)?),
                _ => None,
            }
        })
        .collect()
}
