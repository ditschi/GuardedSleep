//! The texts a binary value can take in a log, and where in the text a match counts.

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::{STANDARD_NO_PAD, URL_SAFE_NO_PAD};

/// How a needle must sit in the text to count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Boundary {
    /// Any occurrence.
    Anywhere,
    /// Not glued to a letter or digit on the left, and followed by a line end (a real or an
    /// escaped one) or the end of the text: `v=0` must not match `rev=0`.
    SdpLine,
}

#[derive(Debug, Clone)]
pub struct Needle {
    pub label: String,
    pub bytes: Vec<u8>,
    pub boundary: Boundary,
}

impl Needle {
    /// Whether the needle sits at byte `at` of `hay` and satisfies its boundary rule.
    pub fn found_at(&self, hay: &[u8], at: usize) -> bool {
        hay[at..].starts_with(&self.bytes) && self.boundary_ok(hay, at)
    }

    fn boundary_ok(&self, hay: &[u8], at: usize) -> bool {
        match self.boundary {
            Boundary::Anywhere => true,
            Boundary::SdpLine => {
                let left_ok = at == 0 || !hay[at - 1].is_ascii_alphanumeric();
                let rest = &hay[at + self.bytes.len()..];
                let right_ok = rest.is_empty()
                    || rest[0] == b'\r'
                    || rest[0] == b'\n'
                    || rest.starts_with(b"\\r")
                    || rest.starts_with(b"\\n");
                left_ok && right_ok
            }
        }
    }
}

pub fn hex(bytes: &[u8], upper: bool) -> String {
    bytes
        .iter()
        .map(|b| {
            if upper {
                format!("{b:02X}")
            } else {
                format!("{b:02x}")
            }
        })
        .collect()
}

/// The unpadded base64 texts of `bytes` as they can appear inside a longer base64 text: the value
/// sits at offset 0, 1 or 2 within a 3-byte group, so the characters that depend on the
/// neighbouring bytes are cut off at both ends. (Padding is a suffix of these texts, so searching
/// the unpadded text finds padded forms too.)
fn base64_inner_variants(bytes: &[u8], url_safe: bool) -> Vec<String> {
    const SKIP: [usize; 3] = [0, 2, 3];
    (0..3)
        .filter_map(|offset| {
            let mut buf = vec![0u8; offset];
            buf.extend_from_slice(bytes);
            let text = if url_safe {
                URL_SAFE_NO_PAD.encode(&buf)
            } else {
                STANDARD_NO_PAD.encode(&buf)
            };
            let end = if buf.len() % 3 == 0 {
                text.len()
            } else {
                text.len().saturating_sub(1)
            };
            let start = SKIP[offset];
            (start < end).then(|| text[start..end].to_owned())
        })
        .collect()
}

/// The needles of one value: every encoding, with equal texts merged under a joined label.
pub fn needles_for(bytes: &[u8]) -> Vec<Needle> {
    let mut by_bytes: BTreeMap<Vec<u8>, Vec<String>> = BTreeMap::new();
    let mut add = |label: &str, text: Vec<u8>| {
        let labels = by_bytes.entry(text).or_default();
        if !labels.iter().any(|l| l == label) {
            labels.push(label.to_owned());
        }
    };
    add("raw", bytes.to_vec());
    add("hex", hex(bytes, false).into_bytes());
    add("HEX", hex(bytes, true).into_bytes());
    for v in base64_inner_variants(bytes, false) {
        add("base64", v.clone().into_bytes());
        add(
            "base64+percent",
            v.replace('+', "%2B").replace('/', "%2F").into_bytes(),
        );
        add(
            "base64+percent",
            v.replace('+', "%2b").replace('/', "%2f").into_bytes(),
        );
    }
    for v in base64_inner_variants(bytes, true) {
        add("base64url", v.into_bytes());
    }
    by_bytes
        .into_iter()
        .map(|(bytes, labels)| Needle {
            label: labels.join("/"),
            bytes,
            boundary: Boundary::Anywhere,
        })
        .collect()
}
