//! Why a text is not an acceptable invite.

/// Why a text is not an acceptable invite. The platform maps each variant to its own copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InviteError {
    /// Not a v4 GuardedSleep invite (foreign text, wrong version, bad key, bad mailbox, too long, no
    /// expiry).
    NotOurCode,
    /// Empty text, or JSON-looking text that is not complete JSON (most likely cut off in a copy).
    IncompletePaste,
    /// A valid invite whose expiry has passed.
    Expired,
}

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
