//! The link quality model (`quiet-link-no-rtp`, `link-supervision` "Link quality from the alert
//! path"): a rating of the verified link from heartbeat round-trip times, late heartbeats and, when
//! the platform has them, ICE statistics and RTP loss. Sans-IO: the caller passes the clock.
// aihealth: disable=primitive_obsession -- the model's inputs are millisecond clocks, counts and fractions of the wire; each is one measured value

use std::collections::VecDeque;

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

/// The window every sample lives in.
const WINDOW_MS: u64 = 120_000;
/// A worse rating applies at once; a better one only after this long in the better class.
const UPGRADE_AFTER_MS: u64 = 60_000;
/// A heartbeat later than interval plus this is late.
const LATE_SLACK_MS: u64 = 2_000;
/// Good needs a p90 round trip below this.
const GOOD_P90_MS: u64 = 400;
/// A p90 round trip above this is poor.
const POOR_P90_MS: u64 = 2_000;
/// Two late heartbeats in the window are poor.
const POOR_LATE_COUNT: usize = 2;
/// Fewer consent replies than this share of the checks sent are poor.
const MIN_CONSENT_SHARE: f64 = 0.7;
/// Fewer checks than this give no verdict: with 4, one reply still in flight is 75 %.
const MIN_CONSENT_CHECKS: u32 = 4;
/// RTP loss from this fraction on is poor.
const POOR_RTP_LOSS: f64 = 0.10;
/// ICE and RTP readings older than this say nothing about the link now.
const READING_MAX_AGE_MS: u64 = 30_000;
/// The short consent window, six 5 s reports: the 2-minute sums need about 40 s to see that the
/// replies stopped and never see a 30 s gap.
const CONSENT_SHORT_WINDOW_MS: u64 = 30_000;

/// The model over a 2-minute window.
#[derive(Debug, Clone)]
pub struct QualityModel {
    interval_ms: u64,
    last_heartbeat: Option<u64>,
    /// Round-trip samples (heartbeat acks and ICE statistics): time and milliseconds.
    samples: VecDeque<(u64, u64)>,
    /// Late heartbeats: time and how many milliseconds beyond the interval the gap was.
    late: VecDeque<(u64, u64)>,
    /// ICE consent reports: time, checks sent and replies received. A reply can land in the next
    /// report, so only sums over several reports say anything.
    consent: VecDeque<(u64, u32, u32)>,
    rtp_loss: Option<(u64, f64)>,
    path: Option<(Option<CandidateType>, Option<NetworkType>)>,
    shown: Class,
    better_since: Option<u64>,
}

/// Whether the replies of `reports`, plus `in_flight` ones still on their way, are below the share
/// of the checks sent.
fn consent_lost<'a>(reports: impl Iterator<Item = &'a (u64, u32, u32)>, in_flight: u32) -> bool {
    let (sent, received) = reports.fold((0u32, 0u32), |(s, r), c| {
        (s.saturating_add(c.1), r.saturating_add(c.2))
    });
    sent >= MIN_CONSENT_CHECKS
        && f64::from(received.saturating_add(in_flight)) / f64::from(sent) < MIN_CONSENT_SHARE
}

/// The rating before the hysteresis, ordered from best to worst.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Class {
    Good,
    Slow(u32),
    Poor,
}

impl Class {
    fn severity(self) -> u8 {
        match self {
            Class::Good => 0,
            Class::Slow(_) => 1,
            Class::Poor => 2,
        }
    }

    fn quality(self) -> LinkQuality {
        match self {
            Class::Good => LinkQuality::Good,
            Class::Slow(expected_delay_s) => LinkQuality::Slow { expected_delay_s },
            Class::Poor => LinkQuality::Poor,
        }
    }
}

impl QualityModel {
    pub fn new(heartbeat_interval_ms: u64) -> Self {
        QualityModel {
            interval_ms: heartbeat_interval_ms,
            last_heartbeat: None,
            samples: VecDeque::new(),
            late: VecDeque::new(),
            consent: VecDeque::new(),
            rtp_loss: None,
            path: None,
            shown: Class::Good,
            better_since: None,
        }
    }

    /// A heartbeat of the peer arrived at `now_ms`; a gap above interval + 2 s is a late one.
    pub fn on_heartbeat(&mut self, now_ms: u64) {
        if let Some(prev) = self.last_heartbeat {
            let gap = now_ms.saturating_sub(prev);
            let limit = self.interval_ms + LATE_SLACK_MS;
            if gap > limit {
                self.late.push_back((now_ms, gap - self.interval_ms));
            }
        }
        self.last_heartbeat = Some(now_ms);
        self.update(now_ms);
    }

    /// A round-trip time from a heartbeat `ack`.
    pub fn on_rtt(&mut self, now_ms: u64, rtt_ms: u64) {
        self.samples.push_back((now_ms, rtt_ms));
        self.update(now_ms);
    }

    pub fn on_ice_stats(&mut self, now_ms: u64, stats: &IceStats) {
        if let Some(rtt) = stats.rtt_ms {
            self.samples.push_back((now_ms, rtt));
        }
        if stats.consent_sent > 0 || stats.consent_received > 0 {
            self.consent
                .push_back((now_ms, stats.consent_sent, stats.consent_received));
        }
        if stats.local_candidate_type.is_some() || stats.network.is_some() {
            self.path = Some((stats.local_candidate_type, stats.network));
        }
        self.update(now_ms);
    }

    /// RTP loss fraction (0..=1) measured while audio flows.
    pub fn on_rtp_loss(&mut self, now_ms: u64, fraction: f64) {
        self.rtp_loss = Some((now_ms, fraction));
        self.update(now_ms);
    }

    /// The rating at `now_ms`, with the 60 s hysteresis applied.
    pub fn rating(&mut self, now_ms: u64) -> QualityRating {
        self.update(now_ms);
        let cause = match self.shown {
            Class::Good => None,
            _ => self.cause(),
        };
        QualityRating {
            quality: self.shown.quality(),
            cause,
        }
    }

    fn cause(&self) -> Option<QualityCause> {
        let (candidate, network) = self.path?;
        if network == Some(NetworkType::Cellular) {
            Some(QualityCause::MobileData)
        } else if candidate == Some(CandidateType::Relay) {
            Some(QualityCause::Relayed)
        } else {
            None
        }
    }

    fn update(&mut self, now_ms: u64) {
        let from = now_ms.saturating_sub(WINDOW_MS);
        self.samples.retain(|(t, _)| *t >= from);
        self.late.retain(|(t, _)| *t >= from);
        self.consent.retain(|(t, _, _)| *t >= from);
        let raw = self.raw_class(now_ms);
        if raw.severity() >= self.shown.severity() {
            self.shown = raw;
            self.better_since = None;
            return;
        }
        let since = *self.better_since.get_or_insert(now_ms);
        if now_ms.saturating_sub(since) >= UPGRADE_AFTER_MS {
            self.shown = raw;
            self.better_since = None;
        }
    }

    /// Too few consent replies over the 2-minute window or over the last 30 s.
    fn consent_poor(&self, now_ms: u64) -> bool {
        let fresh = |t: u64| now_ms.saturating_sub(t) <= READING_MAX_AGE_MS;
        let long_lost = self.consent.back().is_some_and(|(t, _, _)| fresh(*t))
            && consent_lost(self.consent.iter(), 0);
        // The short window has few checks, so the one reply that may still be in flight counts
        // as received.
        let recent = self
            .consent
            .iter()
            .filter(|(t, _, _)| now_ms.saturating_sub(*t) < CONSENT_SHORT_WINDOW_MS);
        long_lost || consent_lost(recent, 1)
    }

    fn raw_class(&self, now_ms: u64) -> Class {
        let fresh = |t: u64| now_ms.saturating_sub(t) <= READING_MAX_AGE_MS;
        let consent_poor = self.consent_poor(now_ms);
        let loss_poor = self
            .rtp_loss
            .is_some_and(|(t, f)| f >= POOR_RTP_LOSS && fresh(t));
        let p90 = self.p90_rtt();
        let slow_path = p90 > POOR_P90_MS || self.late.len() >= POOR_LATE_COUNT;
        let reported_poor = consent_poor || loss_poor;
        if reported_poor || slow_path {
            return Class::Poor;
        }
        let late_excess = self.late.iter().map(|(_, e)| *e).max().unwrap_or(0);
        if p90 < GOOD_P90_MS && self.late.is_empty() {
            return Class::Good;
        }
        let delay_ms = p90.max(late_excess);
        let seconds = u32::try_from(delay_ms.div_ceil(1_000)).unwrap_or(u32::MAX);
        Class::Slow(seconds.max(1))
    }

    /// The 90th percentile (nearest rank) of the round-trip samples; 0 without samples.
    fn p90_rtt(&self) -> u64 {
        let mut all: Vec<u64> = self.samples.iter().map(|(_, ms)| *ms).collect();
        all.sort_unstable();
        let rank = (all.len() * 9).div_ceil(10);
        rank.checked_sub(1)
            .and_then(|i| all.get(i).copied())
            .unwrap_or(0)
    }
}
