//! Why a configuration is refused.

use super::ConfigError;

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ConfigError::InvalidRoomId => "room id must be 1..=128 characters",
            ConfigError::InvalidPsk => "psk must be non-empty base64url",
            ConfigError::InvalidTiming => "intervals and timeouts must be > 0",
            ConfigError::InvalidSeed => "seed must be exactly 32 bytes",
            ConfigError::InvalidParentSecret => "parent secret must be exactly 32 bytes",
            ConfigError::InvalidProjectHost => "project host must be a lower-case DNS name",
            ConfigError::InvalidHub => "a baby hub needs one to five distinct baby pairings",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_reads_as_its_own_sentence() {
        let all = [
            ConfigError::InvalidRoomId,
            ConfigError::InvalidPsk,
            ConfigError::InvalidTiming,
            ConfigError::InvalidSeed,
            ConfigError::InvalidParentSecret,
            ConfigError::InvalidProjectHost,
            ConfigError::InvalidHub,
        ];
        let texts: std::collections::HashSet<String> =
            all.iter().map(ToString::to_string).collect();
        assert_eq!(texts.len(), all.len());
        assert!(texts.iter().all(|t| !t.is_empty()));
        assert_eq!(
            ConfigError::InvalidHub.to_string(),
            "a baby hub needs one to five distinct baby pairings"
        );
    }
}
