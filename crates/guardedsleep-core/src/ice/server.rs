//! One ICE server entry of an attempt.

use serde::{Deserialize, Serialize};

/// One WebRTC ICE server entry of an attempt. STUN entries carry no user name or credential.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct IceServer {
    pub urls: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
}

impl std::fmt::Debug for IceServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let shown = |o: &Option<String>| if o.is_some() { "<redacted>" } else { "<none>" };
        f.debug_struct("IceServer")
            .field("urls", &self.urls)
            .field("username", &shown(&self.username))
            .field("credential", &shown(&self.credential))
            .finish()
    }
}
