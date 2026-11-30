//! The scanner proves itself before its silence means anything.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE_NO_PAD};

use super::encodings::hex;
use super::{Canary, CanarySet};

const CLEAN_TEXT: &[u8] =
    b"heartbeat ok t=1234 level=0 peer=connected\nstats packets=50 jitter=3\n";

/// The secret with `lead` filler bytes before and `tail` after, as a long base64 or hex text a log
/// line could hold: label and text.
fn embedded_texts(secret: &[u8], lead: usize, tail: usize) -> [(&'static str, String); 5] {
    let mut buf = vec![b'q'; lead];
    buf.extend_from_slice(secret);
    buf.extend(std::iter::repeat_n(b'Z', tail));
    [
        ("base64", STANDARD_NO_PAD.encode(&buf)),
        ("base64url", URL_SAFE_NO_PAD.encode(&buf)),
        ("base64 padded", STANDARD.encode(&buf)),
        ("hex", hex(&buf, false)),
        ("HEX", hex(&buf, true)),
    ]
}

impl CanarySet {
    /// Whether scanning `text` finds the canary of that name.
    fn finds(&self, text: &[u8], canary: &str) -> bool {
        self.scan("self-check", text, false)
            .iter()
            .any(|h| h.canary == canary)
    }

    /// Every value of every canary, planted in every encoding and at every base64 alignment inside
    /// noise, must be found; a clean text must not. `Err` names what the scanner missed.
    pub fn self_check(&self) -> Result<(), String> {
        if let Some(hit) = self
            .scan("self-check clean text", CLEAN_TEXT, false)
            .first()
        {
            return Err(format!("clean text flagged: {hit}"));
        }
        let mut missed = Vec::new();
        for canary in &self.canaries {
            self.missed_needles(canary, &mut missed);
            self.missed_alignments(canary, &mut missed);
        }
        if missed.is_empty() {
            return Ok(());
        }
        Err(format!(
            "scanner missed planted values: {}",
            missed.join("; ")
        ))
    }

    /// Each needle of the canary planted between noise lines.
    fn missed_needles(&self, canary: &Canary, missed: &mut Vec<String>) {
        for needle in &canary.needles {
            let mut planted = b"noise before ".to_vec();
            planted.extend_from_slice(&needle.bytes);
            planted.extend_from_slice(b"\nnoise after\n");
            if !self.finds(&planted, &canary.name) {
                missed.push(format!("{} ({})", canary.name, needle.label));
            }
        }
    }

    /// The raw secret inside a longer base64 or hex text, at every offset and with every neighbour.
    fn missed_alignments(&self, canary: &Canary, missed: &mut Vec<String>) {
        let Some(secret) = &canary.secret else {
            return;
        };
        let neighbours = (0..3usize).flat_map(|lead| (0..3usize).map(move |tail| (lead, tail)));
        for (lead, tail) in neighbours {
            for (label, text) in embedded_texts(secret, lead, tail) {
                let line = format!("data={text}\n");
                if !self.finds(line.as_bytes(), &canary.name) {
                    missed.push(format!(
                        "{} ({label}, lead {lead}, tail {tail})",
                        canary.name
                    ));
                }
            }
        }
    }
}
