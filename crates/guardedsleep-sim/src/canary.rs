//! The log canary (AGENTS.md section 7.6, `alpha-connection-model` task 7.1, `add-quality-gates`
//! task 1.3).
//!
//! A run pairs with a known PSK. This module builds every secret value such a run could leak (the
//! PSK, the keys derived from it, the seed, the parent secret with its four subkeys and the
//! `parent_pin` message that carries it, the room id, an issued TURN password) and a scanner that
//! looks for each one in a log in every encoding a careless log line could produce. Plaintext SDP
//! has no known value, so it is found by its markers.
//!
//! Failure messages name the canary and the encoding plus the place, never the value.
//!
//! Encodings searched for every binary value: the raw bytes, lowercase and uppercase hex, standard
//! and URL-safe base64 (padded or not, at any of the three alignments, so a value inside a longer
//! base64 blob is found too) and the percent-escaped form of standard base64. A textual value (the
//! PSK as the config and the invite carry it) is searched as its UTF-8 bytes in the same encodings.
//!
//! [`CanarySet`] holds the canaries: `known` adds what is fixed before a run, `drawn` what the run
//! draws, `scan` searches a text and `self_check` proves the scanner finds every planted value.

// aihealth: disable=primitive_obsession -- the canary scans bytes and text: the scanner works on byte slices, byte offsets and canary names, which are primitives by nature

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE_NO_PAD};
use guardedsleep_core::envelope::{Purpose, derive_key};
use guardedsleep_core::invite::{InviteMailbox, build_invite};
use guardedsleep_core::mailbox::MailboxKind;
use guardedsleep_core::pairing::{PinPurpose, derive_admission_key, derive_room_id, pin_subkey};

/// One finding. `Display` carries names and places only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub canary: String,
    pub encoding: String,
    pub source: String,
    pub line: usize,
}

impl std::fmt::Display for Hit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "canary `{}` ({}) in {}:{}",
            self.canary, self.encoding, self.source, self.line
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct CanarySet {
    canaries: Vec<Canary>,
    /// Built on the first scan after a canary was added.
    index: RefCell<Option<Index>>,
}

impl CanarySet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn names(&self) -> Vec<&str> {
        self.canaries.iter().map(|c| c.name.as_str()).collect()
    }

    pub fn has(&self, name: &str) -> bool {
        self.canaries.iter().any(|c| c.name == name)
    }

    /// Adds a canary unless one of that name exists.
    fn add(&mut self, canary: Canary) {
        if self.has(&canary.name) {
            return;
        }
        self.canaries.push(canary);
        *self.index.borrow_mut() = None;
    }
}

// Encodings: the texts a binary value can take in a log, and where in the text a match counts.

/// How a needle must sit in the text to count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Boundary {
    /// Any occurrence.
    Anywhere,
    /// Not glued to a letter or digit on the left, and followed by a line end (a real or an
    /// escaped one) or the end of the text: `v=0` must not match `rev=0`.
    SdpLine,
}

#[derive(Debug, Clone)]
struct Needle {
    label: String,
    bytes: Vec<u8>,
    boundary: Boundary,
}

impl Needle {
    /// Whether the needle sits at byte `at` of `hay` and satisfies its boundary rule.
    fn found_at(&self, text: &Text, at: usize) -> bool {
        let hay = text.data;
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

/// The letter case of a hex text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Case {
    Lower,
    Upper,
}

fn hex(bytes: &[u8], case: Case) -> String {
    bytes
        .iter()
        .map(|b| match case {
            Case::Lower => format!("{b:02x}"),
            Case::Upper => format!("{b:02X}"),
        })
        .collect()
}

/// Where a text or a value is seen: in log text, or on the wire (a mailbox frame, an SDP in
/// transit) where the room id and SDP legitimately appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Log,
    Wire,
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
fn needles_for(bytes: &[u8]) -> Vec<Needle> {
    let mut by_bytes: BTreeMap<Vec<u8>, Vec<String>> = BTreeMap::new();
    let mut add = |label: &str, text: Vec<u8>| {
        let labels = by_bytes.entry(text).or_default();
        if !labels.iter().any(|l| l == label) {
            labels.push(label.to_owned());
        }
    };
    add("raw", bytes.to_vec());
    add("hex", hex(bytes, Case::Lower).into_bytes());
    add("HEX", hex(bytes, Case::Upper).into_bytes());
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

// One canary: a named value and the needles that find it.

#[derive(Debug, Clone)]
pub struct Canary {
    pub name: String,
    /// The value legitimately travels on the wire (room id in a `hello`, SDP in an offer), so it is
    /// only forbidden in log text, not in the wire payloads the simulation hands to the platform.
    pub wire_ok: bool,
    /// The raw bytes of a binary secret, kept for the alignment self-check.
    secret: Option<Vec<u8>>,
    needles: Vec<Needle>,
}

impl Canary {
    /// A binary secret, searched in every encoding.
    fn secret(name: &str, bytes: &[u8]) -> Canary {
        Canary::searched(name, Scope::Log, bytes)
    }

    /// A textual secret (searched as its UTF-8 bytes, in every encoding of those bytes).
    fn text(name: &str, text: &str) -> Canary {
        Canary::secret(name, text.as_bytes())
    }

    /// Like [`Canary::secret`] for a value that is allowed on the wire.
    fn wire_value(name: &str, bytes: &[u8]) -> Canary {
        Canary::searched(name, Scope::Wire, bytes)
    }

    /// `travels` is `Wire` for a value that legitimately travels on the wire.
    fn searched(name: &str, travels: Scope, bytes: &[u8]) -> Canary {
        Canary {
            name: name.to_owned(),
            wire_ok: travels == Scope::Wire,
            secret: Some(bytes.to_vec()),
            needles: needles_for(bytes),
        }
    }
}

// The canaries that are fixed before a run: the PSK with everything derived from it, the seeds
// and the plaintext-SDP markers.

/// The SDP lines that give plaintext SDP away: label, text and where a match counts.
const SDP_MARKERS: [(&str, &str, Boundary); 5] = [
    (
        "sdp marker a=fingerprint:",
        "a=fingerprint:",
        Boundary::Anywhere,
    ),
    (
        "sdp marker a=ice-ufrag:",
        "a=ice-ufrag:",
        Boundary::Anywhere,
    ),
    ("sdp marker a=ice-pwd:", "a=ice-pwd:", Boundary::Anywhere),
    ("sdp marker m=audio", "m=audio ", Boundary::Anywhere),
    ("sdp marker v=0", "v=0", Boundary::SdpLine),
];

impl CanarySet {
    /// The PSK, everything derived from it and the invite that carries it.
    ///
    /// `suffix` tells two pairings apart in the names (`""` for the one under test).
    pub fn add_pairing(&mut self, suffix: &str, psk: &[u8]) {
        self.add(Canary::secret(&format!("psk{suffix}"), psk));
        let b64url = URL_SAFE_NO_PAD.encode(psk);
        self.add(Canary::text(&format!("psk_b64url{suffix}"), &b64url));
        let b64 = STANDARD.encode(psk);
        self.add(Canary::text(&format!("psk_b64{suffix}"), &b64));
        if let Some(seal) = derive_key(psk, Purpose::Seal) {
            self.add(Canary::secret(
                &format!("envelope_key{suffix}"),
                seal.as_bytes(),
            ));
        }
        if let Ok(adm) = URL_SAFE_NO_PAD.decode(derive_admission_key(psk).to_b64url()) {
            self.add(Canary::secret(&format!("admission_key{suffix}"), &adm));
        }
        // The room id is the base64url text of 16 derived bytes: the raw bytes cover the wire form
        // (alignment 0 of base64url) and every other encoding.
        if let Ok(room) = URL_SAFE_NO_PAD.decode(derive_room_id(psk)) {
            self.add(Canary::wire_value(&format!("room_id{suffix}"), &room));
        }
        // What the QR code and the invite link carry. The relay label is a placeholder: only the
        // key inside decides the verdict.
        let relay = InviteMailbox {
            kind: MailboxKind::Relay,
            url: "wss://relay-0.invalid".to_owned(),
        };
        if let Ok(invite) = build_invite(psk, &[relay], 1, true) {
            self.add(Canary::text(&format!("invite{suffix}"), &invite));
        }
    }

    /// The device name a baby unit sends its parent. It is display data that may travel only
    /// inside the verified DataChannel (`pairing`, "Baby device name"): a mailbox frame, a log line
    /// or a notification must never show it.
    pub fn add_baby_device_name(&mut self, actor: &str, name: &str) {
        self.add(Canary::searched(
            &format!("baby_device_name_{actor}"),
            Scope::Wire,
            name.as_bytes(),
        ));
    }

    /// The seed of one `Link` run (it predicts every nonce and secret the core draws).
    pub fn add_seed(&mut self, name: &str, seed: &[u8]) {
        self.add(Canary::secret(name, seed));
    }

    /// Plaintext SDP has no known value: its markers are searched instead. SDP legitimately
    /// travels as an offer or answer, so only log text is checked.
    pub fn add_sdp_markers(&mut self) {
        let needles = SDP_MARKERS
            .into_iter()
            .map(|(label, text, boundary)| Needle {
                label: label.to_owned(),
                bytes: text.as_bytes().to_vec(),
                boundary,
            })
            .collect();
        self.add(Canary {
            name: "plaintext_sdp".to_owned(),
            wire_ok: true,
            secret: None,
            needles,
        });
    }
}

// The canaries a run draws at run time: the parent secret with its subkeys, the `parent_pin`
// message and issued TURN credentials.

const PIN_SUBKEYS: [(&str, PinPurpose); 4] = [
    ("parent_subkey_parent_tag", PinPurpose::ParentTag),
    ("parent_subkey_baby_tag", PinPurpose::BabyTag),
    ("parent_subkey_parent_proof", PinPurpose::ParentProof),
    ("parent_subkey_baby_proof", PinPurpose::BabyProof),
];

impl CanarySet {
    /// The parent secret and its four HKDF subkeys. Drawn at run time by the parent's core, so the
    /// simulation calls this when the `parent_pinned` event comes out of the first pairing.
    pub fn add_parent_secret(&mut self, secret: &[u8]) {
        self.add(Canary::secret("parent_secret", secret));
        // The hex text is what `ParentPinned` serializes to; covered by the hex encoding above.
        for (name, purpose) in PIN_SUBKEYS {
            if let Some(key) = pin_subkey(secret, purpose) {
                self.add(Canary::secret(name, &key));
            }
        }
    }

    /// The `parent_pin` DataChannel message text (it carries the secret and the device name).
    pub fn add_pin_message(&mut self, text: &str) {
        self.add(Canary::text("parent_pin_message", text));
    }

    /// The raw frame levels of one ambient measurement (`adapt-alert-volume-to-surroundings`):
    /// each value as decimal text (display and debug forms) and as little-endian `f64` bytes, in
    /// every encoding. The level never leaves the parent's device, so no log may carry it. Every
    /// value is its own canary; use distinctive values (four decimals or more), not 0.5.
    pub fn add_ambient_values(&mut self, values: &[f64]) {
        for v in values {
            self.add(Canary::text(&format!("ambient_text_{v}"), &format!("{v}")));
            self.add(Canary::secret(
                &format!("ambient_bytes_{v}"),
                &v.to_le_bytes(),
            ));
        }
    }

    /// An issued TURN credential. Every one is its own canary (the first keeps the plain name), so
    /// a renewed credential is covered as well as the first.
    pub fn add_turn_password(&mut self, password: &str) {
        let n = self
            .canaries
            .iter()
            .filter(|c| c.name.starts_with("turn_password"))
            .count();
        let name = if n == 0 {
            "turn_password".to_owned()
        } else {
            format!("turn_password_{n}")
        };
        self.add(Canary::text(&name, password));
    }

    /// A webhook output: the whole URL (its path carries the token) and the password, each its own
    /// canary, so a failed send that logs either is found.
    pub fn add_webhook_output(&mut self, url: &str, password: &str) {
        self.add(Canary::text("webhook_url", url));
        self.add(Canary::text("webhook_password", password));
    }
}

// Searching a text for the canaries.

/// Needles by their first three bytes, so a scan walks the text once instead of once per needle.
type Index = HashMap<[u8; 3], Vec<(usize, usize)>>;

/// A needle of a canary: positions in `CanarySet::canaries` and `Canary::needles`.
type NeedleAt = (usize, usize);

fn build_index(canaries: &[Canary]) -> Index {
    let mut m: Index = HashMap::new();
    for (ci, c) in canaries.iter().enumerate() {
        for (ni, n) in c.needles.iter().enumerate() {
            if let Some(key) = n.bytes.first_chunk::<3>() {
                m.entry(*key).or_default().push((ci, ni));
            }
        }
    }
    m
}

/// The text of one scan: where it came from, its bytes and its scope (log text or a wire payload).
struct Text<'a> {
    source: &'a str,
    data: &'a [u8],
    scope: Scope,
}

/// A needle found in a text, at a byte offset.
struct Found {
    needle: NeedleAt,
    at: usize,
}

impl CanarySet {
    /// Searches `data` (log text, possibly not UTF-8). `Wire` marks text that is a wire payload by
    /// design (a mailbox frame, an SDP in transit): values that may travel on the wire are skipped
    /// there. One hit per canary and encoding.
    pub fn scan(&self, source: &str, data: &[u8], scope: Scope) -> Vec<Hit> {
        let text = Text {
            source,
            data,
            scope,
        };
        let mut index = self.index.borrow_mut();
        let index = index.get_or_insert_with(|| build_index(&self.canaries));
        self.first_matches(index, &text)
            .iter()
            .filter_map(|found| self.hit(found, &text))
            .collect()
    }

    /// First match per (canary, needle).
    fn first_matches(&self, index: &Index, text: &Text) -> Vec<Found> {
        let mut found: BTreeMap<NeedleAt, usize> = BTreeMap::new();
        for (at, window) in text.data.windows(3).enumerate() {
            let Some(candidates) = window.first_chunk::<3>().and_then(|k| index.get(k)) else {
                continue;
            };
            for &needle in candidates {
                let holds = self
                    .needle(needle, text.scope)
                    .is_some_and(|n| n.found_at(text, at));
                if holds {
                    found.entry(needle).or_insert(at);
                }
            }
        }
        found
            .into_iter()
            .map(|(needle, at)| Found { needle, at })
            .collect()
    }

    /// The needle, unless its canary may travel on the wire and the text is a wire payload.
    fn needle(&self, (ci, ni): NeedleAt, scope: Scope) -> Option<&Needle> {
        let canary = self.canaries.get(ci)?;
        if scope == Scope::Wire && canary.wire_ok {
            return None;
        }
        canary.needles.get(ni)
    }

    fn hit(&self, found: &Found, text: &Text) -> Option<Hit> {
        let (ci, ni) = found.needle;
        let canary = self.canaries.get(ci)?;
        let needle = canary.needles.get(ni)?;
        Some(Hit {
            canary: canary.name.clone(),
            encoding: needle.label.clone(),
            source: text.source.to_owned(),
            line: 1 + text.data[..found.at]
                .iter()
                .filter(|&&b| b == b'\n')
                .count(),
        })
    }
}

// The scanner proves itself before its silence means anything.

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
        ("hex", hex(&buf, Case::Lower)),
        ("HEX", hex(&buf, Case::Upper)),
    ]
}

impl CanarySet {
    /// Whether scanning `text` finds the canary of that name.
    fn finds(&self, text: &[u8], canary: &str) -> bool {
        self.scan("self-check", text, Scope::Log)
            .iter()
            .any(|h| h.canary == canary)
    }

    /// Every value of every canary, planted in every encoding and at every base64 alignment inside
    /// noise, must be found; a clean text must not. `Err` names what the scanner missed.
    pub fn self_check(&self) -> Result<(), String> {
        if let Some(hit) = self
            .scan("self-check clean text", CLEAN_TEXT, Scope::Log)
            .first()
        {
            return Err(format!("clean text flagged: {hit}"));
        }
        let mut missed = Vec::new();
        for canary in &self.canaries {
            missed.extend(self.missed_needles(canary));
            missed.extend(self.missed_alignments(canary));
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
    fn missed_needles(&self, canary: &Canary) -> Vec<String> {
        let mut missed = Vec::new();
        for needle in &canary.needles {
            let mut planted = b"noise before ".to_vec();
            planted.extend_from_slice(&needle.bytes);
            planted.extend_from_slice(b"\nnoise after\n");
            if !self.finds(&planted, &canary.name) {
                missed.push(format!("{} ({})", canary.name, needle.label));
            }
        }
        missed
    }

    /// The raw secret inside a longer base64 or hex text, at every offset and with every neighbour.
    fn missed_alignments(&self, canary: &Canary) -> Vec<String> {
        let mut missed = Vec::new();
        let Some(secret) = &canary.secret else {
            return missed;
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
        missed
    }
}

#[cfg(test)]
mod tests;
