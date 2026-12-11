//! Limits and mode of one relay.

use super::ids::Millis;

/// Who may join.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    /// Public server: it does not know any PSK, so joiners say `hello` and the end-to-end pairing
    /// proof plus DTLS protect the call, as before.
    Open,
    /// LAN relay (phone listener, PC local mode): every joiner must answer a nonce with the
    /// admission key of its pairing (ADR-021 section 1). The joiner names no room: the key that
    /// verifies the answer decides the room, and a relay without keys admits nobody.
    Required,
}

#[derive(Debug, Clone)]
pub struct RelayConfig {
    pub admission: Admission,
    /// Parents per room; the MVP is one baby plus one parent.
    pub max_parents_per_room: usize,
    /// Milliseconds after connect by which `hello` must have completed.
    pub hello_timeout_ms: Millis,
    /// Milliseconds after connect by which a joiner must have been admitted (Required mode).
    pub admission_timeout_ms: Millis,
    /// A connection that did not answer the previous ping within one interval is dropped.
    pub ping_interval_ms: Millis,
    /// Join attempts per client key and minute; 0 disables.
    pub hello_rate_per_min: u32,
    /// New rooms per client key and minute; 0 disables.
    pub new_room_rate_per_min: u32,
    pub max_frame_bytes: usize,
    pub max_connections: usize,
    /// Open connections per client key, so one address cannot hold every slot; 0 disables.
    pub max_connections_per_client: usize,
    /// Frames per connection and minute before the connection has joined (a legitimate client
    /// sends one or two); 0 disables.
    pub frame_rate_unjoined_per_min: u32,
    /// Frames per connection and minute once joined (pings and ICE candidates); 0 disables.
    pub frame_rate_per_min: u32,
    /// Pairings (admission keys) a Required relay holds at once; Open relays hold none. Every
    /// admission answer is checked against every key, so the table stays small.
    pub max_admission_keys: usize,
    /// STUN URLs announced in `welcome.iceServers` (no credential, so a lone member can gather
    /// server-reflexive candidates). Empty omits the field.
    pub stun_urls: Vec<String>,
    /// Lifetime of the TURN credentials the platform signs; `None` means TURN is not configured
    /// and the relay never emits [`RelayEffect::IssueIceServers`](super::RelayEffect). The relay
    /// needs it only to schedule the half-lifetime renewal and to count live credentials; it is no
    /// secret.
    pub turn_credential_ttl_ms: Option<Millis>,
    /// Live TURN credentials per network (see [`Relay::on_connect_in_net`](super::Relay)); 0
    /// issues none.
    pub turn_max_live_per_addr: usize,
}

impl Default for RelayConfig {
    fn default() -> Self {
        Self {
            admission: Admission::Open,
            max_parents_per_room: 1,
            hello_timeout_ms: 30_000,
            admission_timeout_ms: 5_000,
            ping_interval_ms: 10_000,
            hello_rate_per_min: 20,
            new_room_rate_per_min: 10,
            max_frame_bytes: 64 * 1024,
            max_connections: 10_000,
            max_connections_per_client: 16,
            frame_rate_unjoined_per_min: 120,
            frame_rate_per_min: 600,
            max_admission_keys: 4,
            stun_urls: Vec::new(),
            turn_credential_ttl_ms: None,
            // 2 trusted rooms and 1 answering room of one household with the overlap of renewals and a
            // reconnect burst is 14; see openspec/changes/archive/2026-12-11-baby-hub-five-parents/design.md section 7.
            // The cap was 3 before.
            turn_max_live_per_addr: 16,
        }
    }
}
