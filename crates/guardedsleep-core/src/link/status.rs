//! The status the link reports to the UI.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum LinkState {
    /// Started, never verified in this run.
    Connecting,
    Connected,
    Reconnecting,
    /// The peer announced a deliberate stop (ADR-017 §7); no escalation runs.
    PeerStopped,
    FailedNeedsUser,
    Stopped,
}

/// How the connection alarm of levels 2 and 3 reaches the user on this device
/// (`one-quiet-rule` D7): the device that holds a child state is with the child, so its alarm is
/// screen and vibration without a tone; every other device rings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum AlertMode {
    #[default]
    Tone,
    ScreenVibration,
}

impl AlertMode {
    /// Serde skips the default so the common status keeps its wire shape (and the vectors stay
    /// small); readers treat a missing field as `tone`.
    fn is_tone(&self) -> bool {
        matches!(self, Self::Tone)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct LinkStatus {
    pub state: LinkState,
    /// Escalation level 0-3 while `connecting` / `reconnecting`, otherwise 0.
    pub level: u8,
    /// `failed_needs_user` key (see [`message_keys`]).
    pub key: Option<String>,
    /// Troubleshooter hint from level 2 (see [`message_keys`]).
    pub cause: Option<String>,
    /// Parent: sound and vibration of levels 2-3 are muted until this time.
    pub acknowledged_until: Option<u64>,
    /// Monotonic time (same clock as the inputs) of the last verified contact with the peer, so a
    /// UI can show "last contact N min ago". Set while `connecting` (after a first contact),
    /// `reconnecting` and `peer_stopped`; `None` while `connected` (the contact is "now", and a
    /// moving value would re-emit the status on every message) and before any contact.
    pub last_alive_ms: Option<u64>,
    /// Core-clock time the outage started: the last verified contact, or the run start before any
    /// contact. Set while `connecting` and `reconnecting`, otherwise `None`. Read-only, from stored
    /// times (never from `now`), so it stays constant within a level and adds no re-emission.
    pub down_since_ms: Option<u64>,
    /// Core-clock time the next escalation level starts, from the configured thresholds. `None`
    /// at level 3, while acknowledged, and outside `connecting` / `reconnecting`. Constant within
    /// a level, like `down_since_ms`.
    pub next_level_at_ms: Option<u64>,
    /// Parent: `screen_vibration` for levels 2 and 3 while this device holds a child state, else
    /// `tone`.
    #[serde(default, skip_serializing_if = "AlertMode::is_tone")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub alert_mode: AlertMode,
    /// Holder: the hub's loud-child question is open (`one-quiet-rule` D6), from its first ask
    /// until a tap, the end of the state or 45 s without another ask. A missing field means false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub ask_loud_child: bool,
}

impl LinkStatus {
    /// A status outside an outage: level 0 and none of the outage times.
    pub(super) fn plain(state: LinkState, key: Option<String>, cause: Option<String>) -> Self {
        Self {
            state,
            level: 0,
            key,
            cause,
            acknowledged_until: None,
            last_alive_ms: None,
            down_since_ms: None,
            next_level_at_ms: None,
            alert_mode: AlertMode::Tone,
            ask_loud_child: false,
        }
    }
}
