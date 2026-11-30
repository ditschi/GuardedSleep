//! Why a text is not an acceptable invite.

use super::InviteError;

impl InviteError {
    /// Stable snake_case key, used in conformance vectors and at the WASM boundary.
    pub fn as_str(self) -> &'static str {
        match self {
            InviteError::NotOurCode => "not_our_code",
            InviteError::IncompletePaste => "incomplete_paste",
            InviteError::Expired => "expired",
        }
    }
}

impl std::fmt::Display for InviteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::error::Error for InviteError {}
