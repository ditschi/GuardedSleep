//! The error of configuring a core object.

use guardedsleep_core::session::ConfigError;

#[derive(Debug, uniffi::Error)]
pub enum CoreError {
    InvalidConfig { reason: String },
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CoreError::InvalidConfig { reason } => write!(f, "invalid config: {reason}"),
        }
    }
}

impl From<ConfigError> for CoreError {
    fn from(e: ConfigError) -> Self {
        CoreError::InvalidConfig {
            reason: e.to_string(),
        }
    }
}
