//! The kind of path a link runs over, as words: the local ICE candidate type and the network
//! type. Never an address (AGENTS.md section 7.6); they reach the parent in `device_status` and
//! the quality model as context for the cause line.

use serde::{Deserialize, Serialize};

use super::words::WireWord;

/// The type of the local ICE candidate of the selected pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum CandidateType {
    Host,
    Srflx,
    Relay,
}

/// The network the device is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum NetworkType {
    Wifi,
    Cellular,
    Other,
}

impl WireWord for CandidateType {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "host" => Some(CandidateType::Host),
            "srflx" => Some(CandidateType::Srflx),
            "relay" => Some(CandidateType::Relay),
            _ => None,
        }
    }
}

impl WireWord for NetworkType {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "wifi" => Some(NetworkType::Wifi),
            "cellular" => Some(NetworkType::Cellular),
            "other" => Some(NetworkType::Other),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_map_and_unknown_words_are_none() {
        for w in ["host", "srflx", "relay"] {
            assert!(CandidateType::from_word(w).is_some(), "{w}");
        }
        for w in ["wifi", "cellular", "other"] {
            assert!(NetworkType::from_word(w).is_some(), "{w}");
        }
        assert_eq!(CandidateType::from_word("prflx"), None);
        assert_eq!(NetworkType::from_word("Wifi"), None);
    }
}
