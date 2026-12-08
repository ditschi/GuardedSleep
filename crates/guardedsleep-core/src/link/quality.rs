//! The link quality model (`quiet-link-no-rtp`, `link-supervision` "Link quality from the alert
//! path"): a rating of the verified link from heartbeat round-trip times, late heartbeats and, when
//! the platform has them, ICE statistics and RTP loss. Sans-IO: the caller passes the clock.
//!
//! RED stub: every rating is `Good`.

use serde::{Deserialize, Serialize};

use crate::protocol::{CandidateType, NetworkType};

/// How well the alert path works.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum LinkQuality {
    Good,
    /// Alerts arrive late: about `expected_delay_s` whole seconds.
    Slow {
        expected_delay_s: u32,
    },
    Poor,
}

/// What the platform can name as the likely reason (never an address).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum QualityCause {
    MobileData,
    Relayed,
}

/// The platform's ICE statistics of the selected candidate pair, every 5 s. The consent counters
/// count the checks of the 5 s since the previous report, not since the start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct IceStats {
    pub rtt_ms: Option<u64>,
    pub consent_sent: u32,
    pub consent_received: u32,
    pub local_candidate_type: Option<CandidateType>,
    pub network: Option<NetworkType>,
}

/// The rating and the cause the model names for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QualityRating {
    pub quality: LinkQuality,
    pub cause: Option<QualityCause>,
}

/// The model over a 2-minute window.
#[derive(Debug, Clone)]
pub struct QualityModel {
    _interval_ms: u64,
}

impl QualityModel {
    pub fn new(heartbeat_interval_ms: u64) -> Self {
        QualityModel {
            _interval_ms: heartbeat_interval_ms,
        }
    }

    /// A heartbeat of the peer arrived at `now_ms`; a gap above interval + 2 s is a late one.
    pub fn on_heartbeat(&mut self, _now_ms: u64) {}

    /// A round-trip time from a heartbeat `ack`.
    pub fn on_rtt(&mut self, _now_ms: u64, _rtt_ms: u64) {}

    pub fn on_ice_stats(&mut self, _now_ms: u64, _stats: &IceStats) {}

    /// RTP loss fraction (0..=1) measured while audio flows.
    pub fn on_rtp_loss(&mut self, _now_ms: u64, _fraction: f64) {}

    /// The rating at `now_ms`, with the 60 s hysteresis applied.
    pub fn rating(&mut self, _now_ms: u64) -> QualityRating {
        QualityRating {
            quality: LinkQuality::Good,
            cause: None,
        }
    }
}
