//! Searching a text for the canaries.

use std::collections::{BTreeMap, HashMap};

use super::encodings::Needle;
use super::{Canary, CanarySet, Hit};

/// Needles by their first three bytes, so a scan walks the text once instead of once per needle.
pub type Index = HashMap<[u8; 3], Vec<(usize, usize)>>;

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

/// The text of one scan: where it came from, its bytes and whether it is a wire payload.
struct Text<'a> {
    source: &'a str,
    data: &'a [u8],
    wire: bool,
}

/// A needle found in a text, at a byte offset.
struct Found {
    needle: NeedleAt,
    at: usize,
}

impl CanarySet {
    /// Searches `data` (log text, possibly not UTF-8). `wire` marks text that is a wire payload by
    /// design (a mailbox frame, an SDP in transit): values that may travel on the wire are skipped
    /// there. One hit per canary and encoding.
    pub fn scan(&self, source: &str, data: &[u8], wire: bool) -> Vec<Hit> {
        let text = Text { source, data, wire };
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
                    .needle(needle, text.wire)
                    .is_some_and(|n| n.found_at(text.data, at));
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
    fn needle(&self, (ci, ni): NeedleAt, wire: bool) -> Option<&Needle> {
        let canary = self.canaries.get(ci)?;
        if wire && canary.wire_ok {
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
