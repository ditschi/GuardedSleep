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

use std::cell::RefCell;

mod drawn;
mod encodings;
mod entry;
mod known;
mod scan;
mod self_check;

pub use entry::Canary;
use scan::Index;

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

#[cfg(test)]
mod tests;
