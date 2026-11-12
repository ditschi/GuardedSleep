//! UniFFI surface for Kotlin (Android) and Swift (iOS) over `guardedsleep-core` (ADR-015, ADR-020).
//! Wrapper objects only: all safety logic stays in the sans-IO core.

// The UniFFI macros expand to `unsafe` FFI glue. This is the one place besides the wasm facade
// where it is allowed; the workspace lint denies it everywhere else and the core forbids it.
#![allow(unsafe_code)]

use std::sync::{Arc, Mutex};

use guardedsleep_core::hub::{BabyHub, HubAction, HubConfig, HubInput};
use guardedsleep_core::invite::{
    InviteError as CoreInviteError, InviteMailbox, build_invite as core_build_invite,
    parse_invite as core_parse_invite,
};
use guardedsleep_core::link::{Link, LinkAction, LinkConfig, LinkInput};
use guardedsleep_core::session::{Action, ConfigError, Input, Session, SessionConfig};

mod remote_types;

// The namespace keeps the Kotlin package `uniffi.guardedsleep_core` that the Android code imports.
uniffi::setup_scaffolding!("guardedsleep_core");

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

#[derive(uniffi::Object)]
pub struct CoreSession {
    inner: Mutex<Session>,
}

#[uniffi::export]
impl CoreSession {
    #[uniffi::constructor]
    pub fn new(config: SessionConfig) -> Result<Arc<Self>, CoreError> {
        Ok(Arc::new(Self {
            inner: Mutex::new(Session::new(config)?),
        }))
    }

    /// `now_ms` is a monotonic millisecond clock that keeps running in deep sleep.
    pub fn handle(&self, now_ms: u64, input: Input) -> Vec<Action> {
        match self.inner.lock() {
            Ok(mut s) => s.handle(now_ms, input),
            Err(_) => Vec::new(),
        }
    }
}

/// One monitoring relationship (ADR-017). Platforms talk only to this object.
#[derive(uniffi::Object)]
pub struct CoreLink {
    inner: Mutex<Link>,
}

#[uniffi::export]
impl CoreLink {
    #[uniffi::constructor]
    pub fn new(config: LinkConfig) -> Result<Arc<Self>, CoreError> {
        Ok(Arc::new(Self {
            inner: Mutex::new(Link::new(config)?),
        }))
    }

    /// `now_ms` is a monotonic millisecond clock that keeps running in deep sleep; call with
    /// `Tick` at least every 500 ms while monitoring.
    pub fn handle(&self, now_ms: u64, input: LinkInput) -> Vec<LinkAction> {
        match self.inner.lock() {
            Ok(mut l) => l.handle(now_ms, input),
            Err(_) => Vec::new(),
        }
    }

    /// The PSK-derived signaling room id.
    pub fn room_id(&self) -> String {
        match self.inner.lock() {
            Ok(l) => l.room_id().to_owned(),
            Err(_) => String::new(),
        }
    }
}

/// The baby unit's hub: one baby link per saved parent pairing (at most 2) and every rule between
/// them (`multi-parent-pairings`). While monitoring the baby platform talks only to this object.
#[derive(uniffi::Object)]
pub struct CoreBabyHub {
    inner: Mutex<BabyHub>,
}

#[uniffi::export]
impl CoreBabyHub {
    #[uniffi::constructor]
    pub fn new(config: HubConfig) -> Result<Arc<Self>, CoreError> {
        Ok(Arc::new(Self {
            inner: Mutex::new(BabyHub::new(config)?),
        }))
    }

    /// `now_ms` is a monotonic millisecond clock that keeps running in deep sleep; call with
    /// `Tick` at least every 500 ms while monitoring.
    pub fn handle(&self, now_ms: u64, input: HubInput) -> Vec<HubAction> {
        match self.inner.lock() {
            Ok(mut h) => h.handle(now_ms, input),
            Err(_) => Vec::new(),
        }
    }

    /// An input of one link's platform stream: [`HubInput::from_link`] decides which inputs are
    /// hub-wide (one noise gate, one talk arbitration, one phone status) and which stay with the
    /// link, so no host re-implements that mapping.
    pub fn handle_link(&self, now_ms: u64, link: u8, input: LinkInput) -> Vec<HubAction> {
        self.handle(now_ms, HubInput::from_link(link, input))
    }

    /// The PSK-derived signaling room id of one link (empty for an unknown link).
    pub fn room_id(&self, link: u8) -> String {
        match self.inner.lock() {
            Ok(h) => h.room_id(link).unwrap_or_default().to_owned(),
            Err(_) => String::new(),
        }
    }
}

#[uniffi::export]
pub fn default_link_config(
    role: guardedsleep_core::protocol::Role,
    psk_b64url: String,
    seed: Vec<u8>,
) -> LinkConfig {
    LinkConfig::with_defaults(role, psk_b64url, &seed)
}

/// Every status key, cause hint and security-warning key the core can emit.
#[uniffi::export]
pub fn message_keys() -> Vec<String> {
    guardedsleep_core::link::message_keys()
        .iter()
        .map(|k| (*k).to_owned())
        .collect()
}

#[uniffi::export]
pub fn derive_room_id(psk: Vec<u8>) -> String {
    guardedsleep_core::pairing::derive_room_id(&psk)
}

#[uniffi::export]
pub fn default_session_config(
    role: guardedsleep_core::protocol::Role,
    room_id: String,
    psk_b64url: Option<String>,
) -> SessionConfig {
    SessionConfig::with_defaults(role, room_id, psk_b64url)
}

#[uniffi::export]
pub fn encode_psk(bytes: Vec<u8>) -> String {
    guardedsleep_core::pairing::encode_psk(&bytes)
}

/// Why an invite text was rejected (`guardedsleep_core::invite::InviteError`). Kotlin sees it as
/// `InviteException`.
#[derive(Debug, uniffi::Error)]
pub enum InviteError {
    NotOurCode,
    IncompletePaste,
    Expired,
}

impl std::fmt::Display for InviteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            InviteError::NotOurCode => "not_our_code",
            InviteError::IncompletePaste => "incomplete_paste",
            InviteError::Expired => "expired",
        })
    }
}

impl From<CoreInviteError> for InviteError {
    fn from(e: CoreInviteError) -> Self {
        match e {
            CoreInviteError::NotOurCode => InviteError::NotOurCode,
            CoreInviteError::IncompletePaste => InviteError::IncompletePaste,
            CoreInviteError::Expired => InviteError::Expired,
        }
    }
}

/// A valid, unexpired invite. Holds the pairing key: no `Debug`; never log it or put it into an
/// Intent or Bundle.
#[derive(uniffi::Record)]
pub struct ParsedInvite {
    pub psk: Vec<u8>,
    pub mailboxes: Vec<InviteMailbox>,
    pub expires_at_epoch_s: u64,
}

/// Parses a scanned or pasted v4 invite. `now_epoch_s` is the platform's wall clock in seconds.
/// `allow_dev_loopback` accepts loopback `l:` entries and is for debug builds only.
#[uniffi::export]
pub fn parse_invite(
    text: String,
    now_epoch_s: u64,
    allow_dev_loopback: bool,
) -> Result<ParsedInvite, InviteError> {
    let invite = core_parse_invite(&text, now_epoch_s, allow_dev_loopback)?;
    Ok(ParsedInvite {
        psk: invite.psk().to_vec(),
        mailboxes: invite.mailboxes.clone(),
        expires_at_epoch_s: invite.expires_at_epoch_s,
    })
}

/// Builds the v4 invite text for the QR code and the copy action; applies the size budget's drop
/// order and fails with `NotOurCode` if the protected entries alone do not fit.
#[uniffi::export]
pub fn build_invite(
    psk: Vec<u8>,
    mailboxes: Vec<InviteMailbox>,
    expires_at_epoch_s: u64,
    allow_dev_loopback: bool,
) -> Result<String, InviteError> {
    Ok(core_build_invite(
        &psk,
        &mailboxes,
        expires_at_epoch_s,
        allow_dev_loopback,
    )?)
}

/// "Only same Wi-Fi or my own server" for a new invite: the mailbox set without the relay entries
/// whose host is `project_host`. The same rule the core applies to its own set and to updates.
#[uniffi::export]
pub fn filter_only_local(
    mailboxes: Vec<InviteMailbox>,
    project_host: String,
) -> Vec<InviteMailbox> {
    guardedsleep_core::invite::filter_only_local(&mailboxes, Some(&project_host))
}

#[uniffi::export]
pub fn conformance_eval(case_json: String) -> String {
    guardedsleep_core::conformance::evaluate(&case_json)
}

// The test-only envelope entry points (fixed-nonce sealing, key export) must not exist in a build
// without the `conformance` feature, which is what ships.
#[cfg(all(test, not(feature = "conformance")))]
mod release_surface {
    #[test]
    fn envelope_test_entry_points_are_absent() {
        for kind in ["envelope_key", "envelope_seal", "envelope_open"] {
            let case = format!(r#"{{"kind":"{kind}"}}"#);
            let got = super::conformance_eval(case);
            assert!(got.contains("unknown kind"), "{kind}: {got}");
        }
    }
}

#[cfg(test)]
mod hub_handle_link {
    use super::*;
    use guardedsleep_core::pairing::encode_psk;
    use guardedsleep_core::protocol::Role;

    fn hub() -> Arc<CoreBabyHub> {
        let link = |psk: u8, seed: u8| {
            LinkConfig::with_defaults(Role::Baby, encode_psk(&[psk; 32]), &[seed; 32])
        };
        let config = HubConfig {
            links: vec![link(7, 1), link(9, 2)],
            resume: Vec::new(),
        };
        CoreBabyHub::new(config).expect("a valid two-link hub")
    }

    #[test]
    fn handle_link_equals_handle_of_the_mapped_input() {
        let (via_link, via_input) = (hub(), hub());
        let steps = [
            (0, 0, LinkInput::Start { entropy: 5 }),
            (10, 0, LinkInput::MailboxOpened { id: 0 }),
            (20, 1, LinkInput::AudioLevel { rms: 0.4 }),
            (
                30,
                1,
                LinkInput::SetTalkBack {
                    enabled: false,
                    level: guardedsleep_core::talk::TalkLevel::Low,
                    chime: true,
                },
            ),
            (600, 0, LinkInput::Tick),
        ];
        for (now, link, input) in steps {
            let a = via_link.handle_link(now, link, input.clone());
            let b = via_input.handle(now, HubInput::from_link(link, input));
            assert_eq!(a, b);
        }
    }
}
