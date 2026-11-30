//! What the parent UI and the platforms see of a talk: the volume setting, why a talk ended and
//! the state shown.

use serde::{Deserialize, Serialize};

use super::{TALK_LEVEL_DEFAULT_PCT, TALK_LEVEL_MAX_PCT, TALK_LEVEL_MIN_PCT, TALK_LEVEL_STEP_PCT};
use crate::protocol::TalkDenyReason;

/// Talk-back volume of the baby unit in percent of the alarm stream maximum, a step from
/// [`TALK_LEVEL_MIN_PCT`] to [`TALK_LEVEL_MAX_PCT`]. A setting of the baby platform
/// (`set_talk_back`); no message from the parent carries it. On the wire it is the plain number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct TalkLevel {
    pub pct: u8,
}

impl TalkLevel {
    /// The step nearest to `pct`, so any platform value ends up on the 10..=70 grid.
    pub fn new(pct: u8) -> Self {
        let step = u16::from(TALK_LEVEL_STEP_PCT);
        let snapped = (u16::from(pct) + step / 2) / step * step;
        let pct = snapped.clamp(u16::from(TALK_LEVEL_MIN_PCT), u16::from(TALK_LEVEL_MAX_PCT));
        Self { pct: pct as u8 }
    }

    /// This level moved onto the grid.
    pub fn normalized(self) -> Self {
        Self::new(self.pct)
    }
}

impl Default for TalkLevel {
    fn default() -> Self {
        Self {
            pct: TALK_LEVEL_DEFAULT_PCT,
        }
    }
}

/// Why a talk ended on the parent (`TalkState::Ended`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum TalkEndReason {
    /// The parent let go of the button.
    Released,
    /// The 30 second limit.
    Limit,
    /// Neither a grant nor a denial arrived in time.
    NoAnswer,
    /// The attempt closed or was declared lost.
    LinkLost,
    /// The microphone failed or its permission was revoked.
    MicFailed,
    /// An alert sound on the parent unit took precedence.
    Alert,
    /// The baby unit ended it early (talk-back switched off there).
    SwitchedOff,
    /// This link was stopped.
    Stopped,
}

/// The talk state a parent UI shows (`LinkEvent::TalkChanged`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum TalkState {
    /// "One moment": the request is on its way.
    Requesting,
    /// "Speak now": the microphone is attached; `until_ms` is the end of the limit on the core's
    /// clock.
    Talking {
        until_ms: u64,
    },
    Ended {
        reason: TalkEndReason,
    },
    /// The baby unit said no; the reason is `None` when it was unknown.
    Denied {
        reason: Option<TalkDenyReason>,
    },
}
