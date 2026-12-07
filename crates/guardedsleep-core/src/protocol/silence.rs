//! What the parent is told about the baby phone's ability to make noise (ADR-018 section 3,
//! `audio-monitoring`): one value derived from the raw `device_status`, computed once here so
//! every client shows the same thing.

use serde::{Deserialize, Serialize};

use super::device_status::{DeviceStatus, Dnd, Ringer};

/// The single silence value the parent sees. Variant names are the wire/UI words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum SilenceStatus {
    Silent,
    ScreenMayLight,
    MayBuzz,
    MayRing,
    NoAccess,
    Unknown,
}

/// The parent's whole view of the baby's silence: the value and whether the baby is a browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct PeerSilence {
    pub status: SilenceStatus,
    pub web_client: bool,
}

/// A browser baby cannot read ringer, Do Not Disturb or access at all, so none of them is ever
/// reported.
pub fn is_web_client(status: &DeviceStatus) -> bool {
    status.ringer.is_none() && status.dnd.is_none() && status.dnd_access.is_none()
}

fn dnd_blocks(status: &DeviceStatus) -> bool {
    matches!(status.dnd, Some(Dnd::AlarmsOnly | Dnd::Total))
}

fn outcome(status: &DeviceStatus) -> SilenceStatus {
    // The user's own Do Not Disturb silences sounds but does not promise a dark screen.
    if dnd_blocks(status) {
        return SilenceStatus::ScreenMayLight;
    }
    match status.ringer {
        Some(Ringer::Vibrate) => SilenceStatus::MayBuzz,
        Some(Ringer::Normal) => SilenceStatus::MayRing,
        Some(Ringer::Silent) => SilenceStatus::ScreenMayLight,
        Some(Ringer::Unknown) | None => SilenceStatus::Unknown,
    }
}

/// Raw baby status to the silence value; `None` (no status yet) is `Unknown`.
pub fn silence_status(status: Option<&DeviceStatus>) -> SilenceStatus {
    let Some(s) = status else {
        return SilenceStatus::Unknown;
    };
    if is_web_client(s) {
        return SilenceStatus::Unknown;
    }
    // Our own rule: alarms only, visual effects suppressed.
    if s.quiet_active == Some(true) {
        return SilenceStatus::Silent;
    }
    let outcome = outcome(s);
    let can_make_noise = matches!(outcome, SilenceStatus::MayBuzz | SilenceStatus::MayRing);
    if can_make_noise && s.dnd_access == Some(false) {
        SilenceStatus::NoAccess
    } else {
        outcome
    }
}

/// [`silence_status`] and [`is_web_client`] in one call, for the bindings.
pub fn peer_silence(status: Option<&DeviceStatus>) -> PeerSilence {
    PeerSilence {
        status: silence_status(status),
        web_client: status.is_some_and(is_web_client),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peer_silence_composes_both_values() {
        assert_eq!(
            peer_silence(None),
            PeerSilence {
                status: SilenceStatus::Unknown,
                web_client: false
            }
        );
        let web = DeviceStatus::default();
        assert_eq!(
            peer_silence(Some(&web)),
            PeerSilence {
                status: SilenceStatus::Unknown,
                web_client: true
            }
        );
        let native = DeviceStatus {
            ringer: Some(Ringer::Normal),
            ..Default::default()
        };
        assert_eq!(
            peer_silence(Some(&native)),
            PeerSilence {
                status: SilenceStatus::MayRing,
                web_client: false
            }
        );
    }
}
