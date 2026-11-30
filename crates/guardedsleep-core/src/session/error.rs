//! Why a configuration is refused.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    InvalidRoomId,
    InvalidPsk,
    InvalidTiming,
    InvalidSeed,
    InvalidParentSecret,
    InvalidProjectHost,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ConfigError::InvalidRoomId => "room id must be 1..=128 characters",
            ConfigError::InvalidPsk => "psk must be non-empty base64url",
            ConfigError::InvalidTiming => "intervals and timeouts must be > 0",
            ConfigError::InvalidSeed => "seed must be exactly 32 bytes",
            ConfigError::InvalidParentSecret => "parent secret must be exactly 32 bytes",
            ConfigError::InvalidProjectHost => "project host must be a lower-case DNS name",
        })
    }
}
