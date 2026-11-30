//! Default configurations, so the platforms do not repeat the core's defaults.

use guardedsleep_core::link::LinkConfig;
use guardedsleep_core::session::SessionConfig;

#[uniffi::export]
pub fn default_link_config(
    role: guardedsleep_core::protocol::Role,
    psk_b64url: String,
    seed: Vec<u8>,
) -> LinkConfig {
    LinkConfig::with_defaults(role, psk_b64url, &seed)
}

#[uniffi::export]
pub fn default_session_config(
    role: guardedsleep_core::protocol::Role,
    room_id: String,
    psk_b64url: Option<String>,
) -> SessionConfig {
    SessionConfig::with_defaults(role, room_id, psk_b64url)
}
