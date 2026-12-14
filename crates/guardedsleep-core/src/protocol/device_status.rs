//! The coarse baby-phone state shown to the parent (ADR-018): the `device_status` message.
// aihealth: disable=primitive_obsession -- the status is a wire mirror of optional flags and counts; each field is one wire value

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::fields::as_uint;
use super::other_parent::{GateRelation, OtherParent};
use super::scalars::{opt_bool, opt_number_in, opt_uint};
use super::talk_wire::{MAX_TALK_RETRY_MS, TalkAudible, TalkStatus, Talker};
use super::words::{WireWord, opt_word, strict_word};
use crate::noise::{MAX_NOISE_HOLD_MS, MAX_NOISE_WINDOW_MS, MIN_NOISE_WINDOW_MS};
use crate::noise::{MAX_NOISE_THRESHOLD, MIN_NOISE_THRESHOLD};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum Ringer {
    Normal,
    Vibrate,
    Silent,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum Dnd {
    Off,
    AlarmsOnly,
    Priority,
    Total,
    Unknown,
}

/// The kind of the baby's local ICE candidate of the selected pair (`quiet-link-no-rtp`): never
/// an address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum CandidateType {
    Host,
    Srflx,
    Relay,
}

/// The baby's network type as the platform reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum NetworkType {
    Wifi,
    Cellular,
    Other,
}

/// Upper bound accepted for `send_leak_kbps` on the wire.
pub const MAX_SEND_LEAK_KBPS: u64 = 1_000_000;
pub const MAX_NEXT_ALARM_MIN: u32 = 1440;
/// `next_alarm_min` is coarsened to this step (ADR-018 privacy: no exact alarm time).
pub const NEXT_ALARM_STEP_MIN: u32 = 15;

fn coarsen_next_alarm(min: u32) -> u32 {
    (min.min(MAX_NEXT_ALARM_MIN) + NEXT_ALARM_STEP_MIN / 2) / NEXT_ALARM_STEP_MIN
        * NEXT_ALARM_STEP_MIN
}

/// Why a baby unit may stop monitoring reliably (mainly a web/laptop baby). Variant order is the
/// stable wire order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum UnitWarning {
    PageHidden,
    WakeLockOff,
    ResumedFromSleep,
    NotCharging,
    MicPermissionLost,
}

/// Maximum entries accepted in `unit_warnings` on the wire.
pub const MAX_UNIT_WARNINGS: usize = 8;

/// Coarse baby-phone state shown to the parent (ADR-018). Every field may be unknown (`None`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct DeviceStatus {
    /// Rounded to 5 by [`DeviceStatus::normalized`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_pct: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charging: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ringer: Option<Ringer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dnd: Option<Dnd>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alarms_allowed: Option<bool>,
    /// The app may control Do Not Disturb.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dnd_access: Option<bool>,
    /// Our own silence rule is active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quiet_active: Option<bool>,
    /// Minutes until the next alarm clock, rounded to multiples of 15 and capped at
    /// [`MAX_NEXT_ALARM_MIN`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_alarm_min: Option<u32>,
    /// The microphone delivered only digital silence for 30 s (set by the core, not the platform).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mic_silent: Option<bool>,
    /// The baby's live noise-gate threshold (`MIN_NOISE_THRESHOLD..=MAX_NOISE_THRESHOLD`), set by the core.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_threshold: Option<f64>,
    /// The baby's live noise-gate hold in milliseconds for this recipient (set by the core).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_hold_ms: Option<u64>,
    /// The baby's live window of the loud-time rule in milliseconds for this recipient (set by the
    /// core); absent from an old baby (`alarm-on-intermittent-crying`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_window_ms: Option<u64>,
    /// Reliability warnings reported by the baby platform; sorted and deduplicated by
    /// [`DeviceStatus::normalized`] and the parser, omitted on the wire when empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unit_warnings: Vec<UnitWarning>,
    /// Talk-back as this recipient sees it (set by the core of the baby, never by the platform).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub talk: Option<TalkStatus>,
    /// Who talks right now, from this recipient's point of view (set by the core).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub talker: Option<Talker>,
    /// Noise detection is paused while a talk plays (set by the core; omitted when not paused).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_paused: Option<bool>,
    /// While a talk is denied for the cooldown or the budget: milliseconds until the next request
    /// can pass, counted from when this status was sent (set by the core).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub talk_retry_in_ms: Option<u64>,
    /// `uncertain` after three talks in a row that the playback check could not confirm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub talk_audible: Option<TalkAudible>,
    /// The other parent device as this recipient sees it (set by the hub core).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_parent: Option<OtherParent>,
    /// How the other connected parent's gate compares to this recipient's (set by the hub core).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_parent_gate: Option<GateRelation>,
    /// Baby: the send rate in kbit/s measured while the baby was meant to send nothing
    /// (`quiet-link-no-rtp`, set by the core).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_leak_kbps: Option<u32>,
    /// Baby: the kind of its local candidate (never an address).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_candidate: Option<CandidateType>,
    /// Baby: the type of its network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<NetworkType>,
    /// Baby: the microphone did not resume after a retry, so no sound reaches the parent (set by
    /// the core).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_sound: Option<bool>,
    /// Baby hub: this pairing may manage the saved parent devices (set by the core). Its presence
    /// also tells the parent that the baby unit knows the manage messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager: Option<bool>,
    /// Baby hub: manage changes done in this run, a count for the notice and no limit (set by the
    /// core).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manage_changes: Option<u8>,
}

fn sort_dedup_warnings(w: &mut Vec<UnitWarning>) {
    w.sort();
    w.dedup();
}

impl DeviceStatus {
    /// Coarsens the battery to steps of 5 and the alarm horizon to steps of 15 (capped), as sent
    /// on the wire.
    pub fn normalized(&self) -> DeviceStatus {
        let mut s = self.clone();
        s.battery_pct = s.battery_pct.map(|p| {
            let p = u32::from(p.min(100));
            ((p + 2) / 5 * 5) as u8
        });
        s.next_alarm_min = s.next_alarm_min.map(coarsen_next_alarm);
        sort_dedup_warnings(&mut s.unit_warnings);
        s
    }

    /// Reads the fields of a `device_status` message; one field of the wrong type or range
    /// rejects the whole message, an unknown field is ignored.
    pub(super) fn from_fields(o: &Map<String, Value>) -> Option<DeviceStatus> {
        let mut status = DeviceStatus {
            ringer: strict_word(o, "ringer")?,
            dnd: strict_word(o, "dnd")?,
            unit_warnings: parse_unit_warnings(o)?,
            ..Default::default()
        };
        status.read_device_fields(o)?;
        status.read_talk_fields(o)?;
        Some(status)
    }

    fn read_device_fields(&mut self, o: &Map<String, Value>) -> Option<()> {
        self.battery_pct = opt_uint(o, "battery_pct", 100)?.map(|n| n as u8);
        self.charging = opt_bool(o, "charging")?;
        self.alarms_allowed = opt_bool(o, "alarms_allowed")?;
        self.dnd_access = opt_bool(o, "dnd_access")?;
        self.quiet_active = opt_bool(o, "quiet_active")?;
        self.next_alarm_min = opt_uint(o, "next_alarm_min", u64::from(MAX_NEXT_ALARM_MIN))?
            .map(|n| coarsen_next_alarm(n as u32));
        self.mic_silent = opt_bool(o, "mic_silent")?;
        self.noise_threshold = opt_number_in(
            o,
            "noise_threshold",
            MIN_NOISE_THRESHOLD..=MAX_NOISE_THRESHOLD,
        )?;
        self.noise_hold_ms = opt_uint(o, "noise_hold_ms", MAX_NOISE_HOLD_MS)?;
        // Lenient: a window out of range or of the wrong type reads as an old baby; the rest of the
        // status stays (`alarm-on-intermittent-crying`).
        self.noise_window_ms = o
            .get("noise_window_ms")
            .and_then(as_uint)
            .filter(|w| (MIN_NOISE_WINDOW_MS..=MAX_NOISE_WINDOW_MS).contains(w));
        Some(())
    }

    fn read_talk_fields(&mut self, o: &Map<String, Value>) -> Option<()> {
        self.talk = opt_word(o, "talk")?;
        self.talker = opt_word(o, "talker")?;
        self.noise_paused = opt_bool(o, "noise_paused")?;
        self.talk_retry_in_ms = opt_uint(o, "talk_retry_in_ms", MAX_TALK_RETRY_MS)?;
        self.talk_audible = opt_word(o, "talk_audible")?;
        self.other_parent = opt_word(o, "other_parent")?;
        self.other_parent_gate = opt_word(o, "other_parent_gate")?;
        // The `quiet-link-no-rtp` fields, all additive: an old peer simply omits them.
        self.send_leak_kbps = opt_uint(o, "send_leak_kbps", MAX_SEND_LEAK_KBPS)?.map(|n| n as u32);
        self.local_candidate = opt_word(o, "local_candidate")?;
        self.network = opt_word(o, "network")?;
        self.no_sound = opt_bool(o, "no_sound")?;
        self.manager = opt_bool(o, "manager")?;
        self.manage_changes = opt_uint(o, "manage_changes", u64::from(u8::MAX))?.map(|n| n as u8);
        Some(())
    }
}

impl WireWord for CandidateType {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "host" => Some(CandidateType::Host),
            "srflx" => Some(CandidateType::Srflx),
            "relay" => Some(CandidateType::Relay),
            _ => None,
        }
    }
}

impl WireWord for NetworkType {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "wifi" => Some(NetworkType::Wifi),
            "cellular" => Some(NetworkType::Cellular),
            "other" => Some(NetworkType::Other),
            _ => None,
        }
    }
}

impl WireWord for Ringer {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "normal" => Some(Ringer::Normal),
            "vibrate" => Some(Ringer::Vibrate),
            "silent" => Some(Ringer::Silent),
            "unknown" => Some(Ringer::Unknown),
            _ => None,
        }
    }
}

impl WireWord for Dnd {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "off" => Some(Dnd::Off),
            "alarms_only" => Some(Dnd::AlarmsOnly),
            "priority" => Some(Dnd::Priority),
            "total" => Some(Dnd::Total),
            "unknown" => Some(Dnd::Unknown),
            _ => None,
        }
    }
}

impl WireWord for UnitWarning {
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "page_hidden" => Some(UnitWarning::PageHidden),
            "wake_lock_off" => Some(UnitWarning::WakeLockOff),
            "resumed_from_sleep" => Some(UnitWarning::ResumedFromSleep),
            "not_charging" => Some(UnitWarning::NotCharging),
            "mic_permission_lost" => Some(UnitWarning::MicPermissionLost),
            _ => None,
        }
    }
}

/// The optional `unit_warnings` array: at most [`MAX_UNIT_WARNINGS`] known words, sorted and
/// deduplicated.
fn parse_unit_warnings(o: &Map<String, Value>) -> Option<Vec<UnitWarning>> {
    let Some(v) = o.get("unit_warnings") else {
        return Some(Vec::new());
    };
    let arr = v.as_array().filter(|a| a.len() <= MAX_UNIT_WARNINGS)?;
    let mut warnings = arr
        .iter()
        .map(|w| UnitWarning::from_word(w.as_str()?))
        .collect::<Option<Vec<_>>>()?;
    sort_dedup_warnings(&mut warnings);
    Some(warnings)
}
