//! wasm-bindgen surface for the web client and Node conformance tests. JSON strings keep the
//! boundary small; the shapes are the serde forms of `Input` / `Action`. The TypeScript
//! definitions of those shapes are derived from the core types (tsify) and land in the generated
//! `.d.ts`.

// aihealth: disable=primitive_obsession -- wasm-bindgen facade: its parameters are the JS boundary types (JSON strings, byte slices, integers)
// wasm-bindgen expands to `unsafe` glue. This is the one place besides the UniFFI facade where
// it is allowed; the workspace lint denies it everywhere else and the core forbids it.
#![allow(unsafe_code)]

use wasm_bindgen::prelude::*;

use guardedsleep_core::hub::{BabyHub, HubConfig, HubInput};
use guardedsleep_core::link::{Link, LinkConfig, LinkInput};
use guardedsleep_core::session::{Input, Session, SessionConfig};

#[wasm_bindgen]
pub struct WasmSession {
    inner: Session,
}

#[wasm_bindgen]
impl WasmSession {
    #[wasm_bindgen(constructor)]
    pub fn new(config_json: &str) -> Result<WasmSession, JsError> {
        let cfg: SessionConfig = serde_json::from_str(config_json)?;
        let inner = Session::new(cfg).map_err(|e| JsError::new(&e.to_string()))?;
        Ok(Self { inner })
    }

    /// Returns a JSON array of actions.
    pub fn handle(&mut self, now_ms: f64, input_json: &str) -> Result<String, JsError> {
        let input: Input = serde_json::from_str(input_json)?;
        let actions = self.inner.handle(now_ms.max(0.0) as u64, input);
        Ok(serde_json::to_string(&actions)?)
    }
}

/// ADR-017 link. `now_ms` must be monotonic (clamp `Date.now()` so it never goes backwards).
#[wasm_bindgen]
pub struct WasmLink {
    inner: Link,
}

#[wasm_bindgen]
impl WasmLink {
    #[wasm_bindgen(constructor)]
    pub fn new(config_json: &str) -> Result<WasmLink, JsError> {
        let cfg: LinkConfig = serde_json::from_str(config_json)?;
        let inner = Link::new(cfg).map_err(|e| JsError::new(&e.to_string()))?;
        Ok(Self { inner })
    }

    /// Returns a JSON array of `LinkAction`s.
    pub fn handle(&mut self, now_ms: f64, input_json: &str) -> Result<String, JsError> {
        let input: LinkInput = serde_json::from_str(input_json)?;
        let actions = self.inner.handle(now_ms.max(0.0) as u64, input);
        Ok(serde_json::to_string(&actions)?)
    }

    #[wasm_bindgen(js_name = roomId)]
    pub fn room_id(&self) -> String {
        self.inner.room_id().to_owned()
    }
}

/// The baby unit's hub (`multi-parent-pairings`): one link per parent pairing. The web baby unit
/// stays single, so only tests and tools drive it today.
#[wasm_bindgen]
pub struct WasmBabyHub {
    inner: BabyHub,
}

#[wasm_bindgen]
impl WasmBabyHub {
    #[wasm_bindgen(constructor)]
    pub fn new(config_json: &str) -> Result<WasmBabyHub, JsError> {
        let cfg: HubConfig = serde_json::from_str(config_json)?;
        let inner = BabyHub::new(cfg).map_err(|e| JsError::new(&e.to_string()))?;
        Ok(Self { inner })
    }

    /// Returns a JSON array of `HubAction`s.
    pub fn handle(&mut self, now_ms: f64, input_json: &str) -> Result<String, JsError> {
        let input: HubInput = serde_json::from_str(input_json)?;
        let actions = self.inner.handle(now_ms.max(0.0) as u64, input);
        Ok(serde_json::to_string(&actions)?)
    }
}

/// JSON array of every UI key the core can emit.
#[wasm_bindgen(js_name = messageKeys)]
pub fn message_keys() -> String {
    serde_json::to_string(guardedsleep_core::link::message_keys()).unwrap_or_else(|_| "[]".into())
}

/// JSON of the `AlertSetting` of a preset (`"sound_and_vibration"`, `"vibrate_first"`,
/// `"screen_and_sound"`, `"vibrate_only"`, `"screen_only"`). Throws `not_our_code` for any other id.
#[wasm_bindgen(js_name = alertPresetSetting)]
pub fn alert_preset_setting(preset: &str) -> Result<String, JsError> {
    let preset: guardedsleep_core::link::AlertPreset =
        serde_json::from_value(serde_json::Value::String(preset.to_owned()))
            .map_err(|_| JsError::new("not_our_code"))?;
    serde_json::to_string(&preset.setting()).map_err(|_| JsError::new("not_our_code"))
}

/// Validates a custom alert setting from JSON `ChannelPlan`s. Throws `no_channel_now` or
/// `delay_not_offered` when refused, `not_our_code` for malformed JSON; otherwise returns the
/// `AlertSetting` JSON.
#[wasm_bindgen(js_name = customAlertSetting)]
pub fn custom_alert_setting(vibration: &str, sound: &str) -> Result<String, JsError> {
    let plan = |json: &str| {
        serde_json::from_str::<guardedsleep_core::link::ChannelPlan>(json)
            .map_err(|_| JsError::new("not_our_code"))
    };
    let setting = guardedsleep_core::link::AlertSetting::custom(plan(vibration)?, plan(sound)?)
        .map_err(|e| JsError::new(e.as_str()))?;
    serde_json::to_string(&setting).map_err(|_| JsError::new("not_our_code"))
}

/// Whether the `AlertSetting` JSON is risky (no sound). Throws `not_our_code` for malformed JSON.
#[wasm_bindgen(js_name = alertSettingRisks)]
pub fn alert_setting_risks(setting: &str) -> Result<bool, JsError> {
    serde_json::from_str::<guardedsleep_core::link::AlertSetting>(setting)
        .map(|s| s.risks())
        .map_err(|_| JsError::new("not_our_code"))
}

/// JSON array of the delays (milliseconds) a custom channel offers besides Off.
#[wasm_bindgen(js_name = alertDelaysMs)]
pub fn alert_delays_ms() -> String {
    serde_json::to_string(&guardedsleep_core::link::ALERT_DELAYS_MS).unwrap_or_else(|_| "[]".into())
}

/// Lowest noise-gate threshold any message or setting may carry (linear RMS, about -56 dBFS).
#[wasm_bindgen(js_name = minNoiseThreshold)]
pub fn min_noise_threshold() -> f64 {
    guardedsleep_core::noise::MIN_NOISE_THRESHOLD
}

/// Whether a noise gate is risky: a threshold above -30 dBFS or a hold above 10 s. The clients
/// warn and never block.
#[wasm_bindgen(js_name = isRiskyGate)]
pub fn is_risky_gate(threshold: f64, hold_ms: f64) -> bool {
    // The hold is a whole number of milliseconds; a negative or NaN value saturates to 0, which is
    // never risky, so a malformed hold cannot raise a false warning.
    guardedsleep_core::noise::is_risky_gate(threshold, hold_ms as u64)
}

/// Which warning a noise gate earns: `none`, `alerts_late` (hold above 10 s) or
/// `may_not_hear_quiet_crying` (threshold above -30 dBFS, which wins when both apply).
#[wasm_bindgen(js_name = gateWarning)]
pub fn gate_warning(threshold: f64, hold_ms: f64) -> String {
    guardedsleep_core::noise::gate_warning(threshold, hold_ms as u64)
        .key()
        .to_owned()
}

/// How long a parent waits for a quiet request to be answered before it shows a failure (ms).
#[wasm_bindgen(js_name = silenceRequestWindowMs)]
pub fn silence_request_window_ms() -> u32 {
    u32::try_from(guardedsleep_core::link::SILENCE_REQUEST_WINDOW_MS).unwrap_or(u32::MAX)
}

#[wasm_bindgen(js_name = deriveRoomId)]
pub fn derive_room_id(psk: &[u8]) -> String {
    guardedsleep_core::pairing::derive_room_id(psk)
}

/// Parses a scanned or pasted v4 invite. Returns JSON, `{"type":"ok","psk_b64url":..,"mailboxes":
/// [{"kind":"relay"|"lan","url":..}],"expires_at_epoch_s":..}` or `{"type":"error","error":
/// "not_our_code"|"incomplete_paste"|"expired"}`; the `packages/core-wasm` wrapper turns it into a
/// typed result. `now_epoch_s` is wall-clock seconds; `allow_dev_loopback` is for dev builds only.
#[wasm_bindgen(js_name = parseInvite)]
pub fn parse_invite(text: &str, now_epoch_s: f64, allow_dev_loopback: bool) -> String {
    match guardedsleep_core::invite::parse_invite(
        text,
        now_epoch_s.max(0.0) as u64,
        allow_dev_loopback,
    ) {
        Ok(inv) => serde_json::json!({
            "type": "ok",
            "psk_b64url": guardedsleep_core::pairing::encode_psk(inv.psk()),
            "mailboxes": inv.mailboxes,
            "expires_at_epoch_s": inv.expires_at_epoch_s,
        }),
        Err(e) => serde_json::json!({ "type": "error", "error": e.as_str() }),
    }
    .to_string()
}

/// Builds the v4 invite text from a JSON array of `{"kind","url"}` mailboxes (the
/// `packages/core-wasm` wrapper passes typed values). Throws the snake_case error key if the inputs
/// are not a valid invite or the protected entries alone exceed the size budget.
#[wasm_bindgen(js_name = buildInvite)]
pub fn build_invite(
    psk: &[u8],
    mailboxes_json: &str,
    expires_at_epoch_s: f64,
    allow_dev_loopback: bool,
) -> Result<String, JsError> {
    let mailboxes: Vec<guardedsleep_core::invite::InviteMailbox> =
        serde_json::from_str(mailboxes_json).map_err(|_| JsError::new("not_our_code"))?;
    guardedsleep_core::invite::build_invite(
        psk,
        &mailboxes,
        expires_at_epoch_s.max(0.0) as u64,
        allow_dev_loopback,
    )
    .map_err(|e| JsError::new(e.as_str()))
}

/// "Only same Wi-Fi or my own server" for a new invite: a JSON array of `{"kind","url"}` mailboxes
/// without the relay entries whose host is `project_host`. Throws `not_our_code` for bad JSON.
#[wasm_bindgen(js_name = filterOnlyLocal)]
pub fn filter_only_local(mailboxes_json: &str, project_host: &str) -> Result<String, JsError> {
    let mailboxes: Vec<guardedsleep_core::invite::InviteMailbox> =
        serde_json::from_str(mailboxes_json).map_err(|_| JsError::new("not_our_code"))?;
    let kept = guardedsleep_core::invite::filter_only_local(&mailboxes, Some(project_host));
    serde_json::to_string(&kept).map_err(|_| JsError::new("not_our_code"))
}

/// JSON array of the built-in connection alarm tones (`AlarmTone[]`) in picker order. Throws
/// `not_our_code` if serialization fails (it cannot for these types).
#[wasm_bindgen(js_name = alarmTones)]
pub fn alarm_tones() -> Result<String, JsError> {
    serde_json::to_string(&guardedsleep_core::alarm_tone::alarm_tones())
        .map_err(|_| JsError::new("not_our_code"))
}

/// JSON array (`ToneSegment[]`) of the urgent tone of the not-connected chain (fixed).
#[wasm_bindgen(js_name = urgentTone)]
pub fn urgent_tone() -> Result<String, JsError> {
    serde_json::to_string(&guardedsleep_core::alarm_tone::urgent_tone())
        .map_err(|_| JsError::new("not_our_code"))
}

/// JSON array (`ToneSegment[]`) of the positive tone on connection.
#[wasm_bindgen(js_name = connectedChime)]
pub fn connected_chime() -> Result<String, JsError> {
    serde_json::to_string(&guardedsleep_core::alarm_tone::connected_chime())
        .map_err(|_| JsError::new("not_our_code"))
}

/// JSON of the `AlarmTone` for a stored id; an unknown, empty or overlong value gives `classic`.
/// Throws `not_our_code` if serialization fails (it cannot for these types).
#[wasm_bindgen(js_name = resolveAlarmTone)]
pub fn resolve_alarm_tone(id: &str) -> Result<String, JsError> {
    serde_json::to_string(&guardedsleep_core::alarm_tone::resolve_alarm_tone(id))
        .map_err(|_| JsError::new("not_our_code"))
}

/// JSON of the `AlarmToneDemo` (segments and gain) for a stored id and `kind` (`"preview"` or
/// `"test"`). Throws `not_our_code` for any other kind.
#[wasm_bindgen(js_name = alarmToneDemo)]
pub fn alarm_tone_demo(id: &str, kind: &str) -> Result<String, JsError> {
    use guardedsleep_core::alarm_tone::AlarmToneDemoKind;
    let kind = match kind {
        "preview" => AlarmToneDemoKind::Preview,
        "test" => AlarmToneDemoKind::Test,
        _ => return Err(JsError::new("not_our_code")),
    };
    serde_json::to_string(&guardedsleep_core::alarm_tone::alarm_tone_demo(id, kind))
        .map_err(|_| JsError::new("not_our_code"))
}

/// JSON of the `PeerSilence` (`{status, web_client}`) for a baby's `DeviceStatus` as JSON, or
/// `null` when no status arrived yet. Throws `not_our_code` for JSON that is not a status.
#[wasm_bindgen(js_name = peerSilence)]
pub fn peer_silence(status_json: &str) -> Result<String, JsError> {
    let status: Option<guardedsleep_core::protocol::DeviceStatus> =
        serde_json::from_str(status_json).map_err(|_| JsError::new("not_our_code"))?;
    serde_json::to_string(&guardedsleep_core::protocol::peer_silence(status.as_ref()))
        .map_err(|_| JsError::new("not_our_code"))
}

/// The relay admission key of a pairing (base64url, 43 characters) from its PSK in base64url, the
/// form the web controller holds. Local PC mode hands it to the local binary (`PUT /admission`);
/// the PSK itself never leaves the page. Throws `not_our_code` for a PSK that is not base64url.
#[wasm_bindgen(js_name = deriveAdmissionKey)]
pub fn derive_admission_key(psk_b64url: &str) -> Result<String, JsError> {
    // The key wipes itself on drop; only its base64url form leaves.
    guardedsleep_core::pairing::derive_admission_key_from_b64url(psk_b64url)
        .map(|key| key.to_b64url())
        .ok_or_else(|| JsError::new("not_our_code"))
}

#[wasm_bindgen(js_name = conformanceEval)]
pub fn conformance_eval(case_json: &str) -> String {
    guardedsleep_core::conformance::evaluate(case_json)
}

// The test-only envelope entry points (fixed-nonce sealing, key export) must not exist in a build
// without the `conformance` feature, which is what ships.
#[cfg(all(test, not(feature = "conformance")))]
mod release_surface {
    #[test]
    fn envelope_test_entry_points_are_absent() {
        for kind in ["envelope_key", "envelope_seal", "envelope_open"] {
            let case = format!(r#"{{"kind":"{kind}"}}"#);
            let got = super::conformance_eval(&case);
            assert!(got.contains("unknown kind"), "{kind}: {got}");
        }
    }
}

// The wasm entry point only forwards the core's stable warning key; a native test keeps a mutant
// that returns a constant from surviving (the web client switches on these strings).
#[cfg(test)]
mod gate_warning_keys {
    #[test]
    fn forwards_the_core_key_for_each_warning() {
        assert_eq!(super::gate_warning(0.01, 5_000.0), "none");
        assert_eq!(super::gate_warning(0.01, 10_001.0), "alerts_late");
        assert_eq!(
            super::gate_warning(0.1778, 5_000.0),
            "may_not_hear_quiet_crying"
        );
    }
}
