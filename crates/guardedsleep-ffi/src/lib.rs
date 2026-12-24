//! UniFFI surface for Kotlin (Android) and Swift (iOS) over `guardedsleep-core` (ADR-015, ADR-020).
//! Wrapper objects only: all safety logic stays in the sans-IO core.

// aihealth: disable=primitive_obsession -- UniFFI facade: its parameters are the Kotlin boundary types (String, Vec<u8>, integers)
// The UniFFI macros expand to `unsafe` FFI glue. This is the one place besides the wasm facade
// where it is allowed; the workspace lint denies it everywhere else and the core forbids it.
#![allow(unsafe_code)]

use std::sync::{Arc, Mutex, MutexGuard};

use guardedsleep_core::hub::{BabyHub, HubAction, HubConfig, HubInput, LinkId, LinkResume};
use guardedsleep_core::invite::{
    InviteError as CoreInviteError, InviteMailbox, build_invite as core_build_invite,
    parse_invite as core_parse_invite,
};
use guardedsleep_core::link::{Link, LinkAction, LinkConfig, LinkInput};
use guardedsleep_core::noise::GateWarning;
use guardedsleep_core::session::{Action, ConfigError, Input, Session, SessionConfig};

mod lan_relay;
pub use lan_relay::{LanRelay, LanRelayEffect, LanRelayError};
mod remote_types;

// The namespace keeps the Kotlin package `uniffi.guardedsleep_core` that the Android code imports.
uniffi::setup_scaffolding!("guardedsleep_core");

/// Locks a core object. A poisoned lock means an earlier call panicked half-way through a state
/// change, so the state may be half-updated: continuing (or answering with empty actions, which
/// would silence alarms without a trace) is wrong. Fail loudly instead; release builds use
/// `panic = "abort"`, so this only ever fires where unwinding is on (debug and tests), and UniFFI
/// reports the panic to the host as an exception.
#[allow(clippy::panic)] // fail-closed on corrupt state is the point; see above
pub(crate) fn lock_core<'a, T>(m: &'a Mutex<T>, what: &str) -> MutexGuard<'a, T> {
    m.lock()
        .unwrap_or_else(|_| panic!("{what} state is poisoned by an earlier panic"))
}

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

/// The baby unit's hub: one link per parent pairing (`multi-parent-pairings`). A baby platform
/// talks only to this object, never to a `CoreLink`.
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

    /// `now_ms` is a monotonic millisecond clock that keeps running in deep sleep.
    pub fn handle(&self, now_ms: u64, input: HubInput) -> Vec<HubAction> {
        lock_core(&self.inner, "BabyHub").handle(now_ms, input)
    }

    /// One link platform's input stream (what a `CoreLink` host feeds): the hub sorts hub-wide
    /// inputs (start, stop, tick, level, clock, network, phone status, gate settings) from the
    /// link's own, so a platform keeps no list of them.
    pub fn handle_link(&self, now_ms: u64, link: LinkId, input: LinkInput) -> Vec<HubAction> {
        self.handle(now_ms, HubInput::from_link(link, input))
    }

    /// The persisted resume bits (one per link, in link order) for the start that resumes a
    /// session after the process died; call before that start.
    pub fn set_resume(&self, resume: Vec<LinkResume>) {
        lock_core(&self.inner, "BabyHub").set_resume(&resume);
    }

    /// The PSK-derived signaling room id of link `link`, empty for an unknown link.
    pub fn room_id(&self, link: u8) -> String {
        let hub = lock_core(&self.inner, "BabyHub");
        hub.room_id(LinkId(link)).unwrap_or_default().to_owned()
    }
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
        lock_core(&self.inner, "Session").handle(now_ms, input)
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
        lock_core(&self.inner, "Link").handle(now_ms, input)
    }

    /// The PSK-derived signaling room id.
    pub fn room_id(&self) -> String {
        lock_core(&self.inner, "Link").room_id().to_owned()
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
/// The JSON payload of an output event, stamped with `ts_ms` (Unix milliseconds, UTC).
#[uniffi::export]
pub fn render_output_json(event: guardedsleep_core::output::OutputEvent, ts_ms: u64) -> String {
    guardedsleep_core::output::render_output_json(&event, ts_ms)
}

/// A noise level (RMS, 0..1) on the level meter's 0 to 100 scale.
#[uniffi::export]
pub fn meter_level(rms: f64) -> u8 {
    guardedsleep_core::output::meter_level(rms)
}

/// How often the baby unit's invite screen sends its alive sign while in front (ms); the core
/// ends the invite after three times this without one.
#[uniffi::export]
pub fn invite_alive_every_ms() -> u64 {
    guardedsleep_core::hub::INVITE_ALIVE_EVERY_MS
}

/// How many parent devices a baby unit serves at once (`hub::MAX_TRUSTED_PARENT_LINKS`).
#[uniffi::export]
pub fn parent_places() -> u8 {
    u8::try_from(guardedsleep_core::hub::MAX_TRUSTED_PARENT_LINKS).unwrap_or(u8::MAX)
}

/// How many parent links a baby device saves (`guardedsleep_core::hub::MAX_SAVED_PARENT_LINKS`);
/// the Android cap of saved parent devices is tested against it.
#[uniffi::export]
pub fn max_saved_parent_links() -> u8 {
    u8::try_from(guardedsleep_core::hub::MAX_SAVED_PARENT_LINKS).unwrap_or(u8::MAX)
}

#[uniffi::export]
pub fn message_keys() -> Vec<String> {
    guardedsleep_core::link::message_keys()
        .iter()
        .map(|k| (*k).to_owned())
        .collect()
}

/// Why a custom alert setting is refused (`guardedsleep_core::link::AlertSettingError`). Kotlin
/// sees it as `AlertSettingRefusedException`.
#[derive(Debug, uniffi::Error)]
pub enum AlertSettingRefused {
    NoChannelNow,
    DelayNotOffered,
}

impl std::fmt::Display for AlertSettingRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            AlertSettingRefused::NoChannelNow => "no_channel_now",
            AlertSettingRefused::DelayNotOffered => "delay_not_offered",
        })
    }
}

/// The plans of one of the five alert presets.
#[uniffi::export]
pub fn alert_preset_setting(
    preset: guardedsleep_core::link::AlertPreset,
) -> guardedsleep_core::link::AlertSetting {
    preset.setting()
}

/// Validates a custom alert setting; the settings UI calls it before `SetAlertSetting`.
#[uniffi::export]
pub fn custom_alert_setting(
    vibration: guardedsleep_core::link::ChannelPlan,
    sound: guardedsleep_core::link::ChannelPlan,
) -> Result<guardedsleep_core::link::AlertSetting, AlertSettingRefused> {
    use guardedsleep_core::link::{AlertSetting, AlertSettingError};
    AlertSetting::custom(vibration, sound).map_err(|e| match e {
        AlertSettingError::NoChannelNow => AlertSettingRefused::NoChannelNow,
        AlertSettingError::DelayNotOffered => AlertSettingRefused::DelayNotOffered,
    })
}

/// Whether a setting is risky: no sound, so the parent is assumed to be awake. The platform shows
/// the warning once per setting.
#[uniffi::export]
pub fn alert_setting_risks(setting: guardedsleep_core::link::AlertSetting) -> bool {
    setting.risks()
}

/// The delays (milliseconds) a custom channel offers besides Off.
#[uniffi::export]
pub fn alert_delays_ms() -> Vec<u64> {
    guardedsleep_core::link::ALERT_DELAYS_MS.to_vec()
}

/// Length (milliseconds) of the warning tone that starts the alert sound; the child's audio follows
/// it. The platform renders exactly this long instead of a second literal.
#[uniffi::export]
pub fn alert_tone_ms() -> u64 {
    guardedsleep_core::link::ALERT_TONE_MS
}

/// Lowest noise-gate threshold any message or setting may carry (linear RMS, about -56 dBFS). The
/// clients clamp their slider and stored value with it instead of a second literal.
#[uniffi::export]
pub fn min_noise_threshold() -> f64 {
    guardedsleep_core::noise::MIN_NOISE_THRESHOLD
}

/// Which warning a noise gate earns; a threshold above -30 dBFS wins over a hold above 10 s.
#[uniffi::export]
pub fn gate_warning(threshold: f64, hold_ms: u64) -> GateWarning {
    guardedsleep_core::noise::gate_warning(threshold, hold_ms)
}

/// How long a parent waits for a quiet request to be answered before it shows a failure (ms).
/// Signed because Kotlin's `Long` is the natural duration type; the value is 11 000.
#[uniffi::export]
pub fn silence_request_window_ms() -> i64 {
    i64::try_from(guardedsleep_core::link::SILENCE_REQUEST_WINDOW_MS).unwrap_or(i64::MAX)
}

/// The silence value and the web-client flag for a baby's status (`None`: no status yet). The
/// mapping lives in the core so Android and the web client agree.
#[uniffi::export]
pub fn peer_silence(
    status: Option<guardedsleep_core::protocol::DeviceStatus>,
) -> guardedsleep_core::protocol::PeerSilence {
    guardedsleep_core::protocol::peer_silence(status.as_ref())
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

/// The built-in connection alarm tones in picker order (Classic, Low, Beacon, Rising, Chime).
#[uniffi::export]
pub fn alarm_tones() -> Vec<guardedsleep_core::alarm_tone::AlarmTone> {
    guardedsleep_core::alarm_tone::alarm_tones()
}

/// The urgent tone of the not-connected chain (fixed; the tone pair does not change it).
#[uniffi::export]
pub fn urgent_tone() -> Vec<guardedsleep_core::alarm_tone::ToneSegment> {
    guardedsleep_core::alarm_tone::urgent_tone()
}

/// The positive tone on connection: 3 rising notes, quieter than the soft tone.
#[uniffi::export]
pub fn connected_chime() -> Vec<guardedsleep_core::alarm_tone::ToneSegment> {
    guardedsleep_core::alarm_tone::connected_chime()
}

/// The tone for a stored id; an unknown, empty or overlong value gives `classic` (never silent).
#[uniffi::export]
pub fn resolve_alarm_tone(id: String) -> guardedsleep_core::alarm_tone::AlarmTone {
    guardedsleep_core::alarm_tone::resolve_alarm_tone(&id)
}

/// The preview or test sequence of the tone with this stored id (unknown gives `classic`).
#[uniffi::export]
pub fn alarm_tone_demo(
    id: String,
    kind: guardedsleep_core::alarm_tone::AlarmToneDemoKind,
) -> guardedsleep_core::alarm_tone::AlarmToneDemo {
    guardedsleep_core::alarm_tone::alarm_tone_demo(&id, kind)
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

// The chain tones reach Kotlin unchanged: the urgent tone is audible and the chime is quieter.
#[cfg(test)]
mod chain_tones {
    #[test]
    fn urgent_tone_and_chime_are_not_empty_and_the_chime_is_quieter() {
        let loud = |t: &[guardedsleep_core::alarm_tone::ToneSegment]| {
            t.iter().map(|s| s.peak()).fold(0.0_f64, f64::max)
        };
        let urgent = super::urgent_tone();
        let chime = super::connected_chime();
        assert!(!urgent.is_empty() && !chime.is_empty());
        assert!(loud(&chime) < loud(&urgent));
    }
}

#[cfg(test)]
mod invite_constants {
    #[test]
    fn the_alive_interval_and_the_places_come_from_the_core() {
        assert_eq!(
            super::invite_alive_every_ms(),
            guardedsleep_core::hub::INVITE_ALIVE_EVERY_MS
        );
        assert_eq!(super::invite_alive_every_ms(), 5_000);
        assert_eq!(super::parent_places(), 2);
    }
}

#[cfg(test)]
mod saved_parent_links {
    #[test]
    fn a_baby_device_saves_ten_parent_links() {
        assert_eq!(super::max_saved_parent_links(), 10);
    }
}

#[cfg(test)]
mod lock_tests {
    use super::*;

    #[test]
    fn a_poisoned_core_lock_fails_loudly_instead_of_continuing() {
        let m = Arc::new(Mutex::new(0u8));
        let m2 = Arc::clone(&m);
        let _ = std::thread::spawn(move || {
            let _g = m2.lock();
            std::panic::resume_unwind(Box::new("half-way through a state change"));
        })
        .join();
        assert!(m.is_poisoned());
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            drop(lock_core(&m, "Link"));
        }));
        assert!(r.is_err(), "a poisoned lock must not hand out the state");
    }

    #[test]
    fn a_healthy_core_lock_is_handed_out() {
        let m = Mutex::new(7u8);
        assert_eq!(*lock_core(&m, "Link"), 7);
    }
}
