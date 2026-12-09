//! The rating of a verified link, from the delay of the alert path (`quiet-link-no-rtp`, design
//! section 5). The alert travels over the reliable DataChannel, so loss shows up as delay: the
//! model rates heartbeat round-trip times and late heartbeats over a 2-minute window, and adds
//! the platform's ICE statistics and RTP loss when it has them. Pure: the link feeds it the
//! clock, it never reads one.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::protocol::{CandidateType, NetworkType};

/// The rating the parent shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum LinkQuality {
    Good,
    /// Alerts may arrive about `expected_delay_s` seconds late.
    Slow {
        expected_delay_s: u32,
    },
    Poor,
}

/// What made the rating worse than `good`; shown as the cause line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum QualityCause {
    HighDelay,
    LateHeartbeats,
    ConsentLoss,
    RtpLoss,
}

/// What the platform reads from the ICE candidate pair every 5 seconds, where it can. Counters
/// are cumulative (the core takes the differences). Only the candidate *type*, never an address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct IceStats {
    #[serde(default)]
    pub rtt_ms: Option<u64>,
    #[serde(default)]
    pub consent_sent: u64,
    #[serde(default)]
    pub consent_received: u64,
    #[serde(default)]
    pub local_candidate_type: Option<CandidateType>,
    #[serde(default)]
    pub network: Option<NetworkType>,
}

/// A time or a duration in milliseconds: the clock the link feeds in, a round-trip time, a gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Millis(pub(super) u64);

/// RTP packets lost and received since the last report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RtpCounts {
    pub(super) lost: u64,
    pub(super) received: u64,
}

pub(super) const WINDOW_MS: u64 = 120_000;
/// How long the better class must hold before it replaces the shown one.
pub(super) const UPGRADE_HOLD_MS: u64 = 60_000;
/// A heartbeat is late when its gap exceeds the interval by more than this.
pub(super) const LATE_MARGIN_MS: u64 = 2_000;
pub(super) const GOOD_BELOW_MS: u64 = 400;
pub(super) const POOR_ABOVE_MS: u64 = 2_000;
/// Fewest consent checks and RTP packets in the window before their loss rate counts.
pub(super) const MIN_CONSENT_SENT: u64 = 4;
pub(super) const MIN_RTP_PACKETS: u64 = 100;

/// The rating changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rated {
    pub(super) quality: LinkQuality,
    pub(super) cause: Option<QualityCause>,
}

#[derive(Debug)]
pub(super) struct QualityModel {
    interval_ms: u64,
    rtt: VecDeque<(u64, u64)>,
    late: VecDeque<(u64, u64)>,
    consent: VecDeque<(u64, u64, u64)>,
    rtp: VecDeque<(u64, u64, u64)>,
    consent_prev: Option<(u64, u64)>,
    last_arrival: Option<u64>,
    gap_counted: bool,
    shown: Rated,
    better_since: Option<u64>,
    pub(super) candidate: Option<CandidateType>,
    pub(super) network: Option<NetworkType>,
}

impl QualityModel {
    pub(super) fn new(interval: Millis) -> Self {
        Self {
            interval_ms: interval.0,
            rtt: VecDeque::new(),
            late: VecDeque::new(),
            consent: VecDeque::new(),
            rtp: VecDeque::new(),
            consent_prev: None,
            last_arrival: None,
            gap_counted: false,
            shown: Rated {
                quality: LinkQuality::Good,
                cause: None,
            },
            better_since: None,
            candidate: None,
            network: None,
        }
    }

    /// The rating shown now.
    pub(super) fn shown(&self) -> Rated {
        self.shown
    }

    /// A heartbeat round-trip time (from the heartbeat echo or the ICE statistics).
    pub(super) fn rtt(&mut self, now: Millis, rtt: Millis) {
        self.rtt.push_back((now.0, rtt.0));
    }

    /// A heartbeat of the peer arrived: a gap above interval + 2 s makes it late.
    pub(super) fn heartbeat_arrived(&mut self, now: Millis) {
        if let Some(last) = self.last_arrival {
            let gap = now.0.saturating_sub(last);
            if gap > self.interval_ms + LATE_MARGIN_MS {
                self.note_lateness(now, Millis(gap - self.interval_ms));
            }
        }
        self.gap_counted = false;
        self.last_arrival = Some(now.0);
    }

    /// One lateness per gap: a gap that was counted while it lasted only grows.
    fn note_lateness(&mut self, now: Millis, lateness: Millis) {
        match (self.gap_counted, self.late.back_mut()) {
            (true, Some(entry)) => entry.1 = entry.1.max(lateness.0),
            _ => self.late.push_back((now.0, lateness.0)),
        }
        self.gap_counted = true;
    }

    /// The platform's ICE statistics; counters are cumulative, a smaller one means a restart.
    pub(super) fn ice(&mut self, now: Millis, stats: &IceStats) {
        if let Some(rtt) = stats.rtt_ms {
            self.rtt(now, Millis(rtt));
        }
        let (prev_sent, prev_received) = self.consent_prev.unwrap_or((0, 0));
        let restarted = stats.consent_sent < prev_sent || stats.consent_received < prev_received;
        let (base_sent, base_received) = if restarted {
            (0, 0)
        } else {
            (prev_sent, prev_received)
        };
        let sent = stats.consent_sent - base_sent;
        let received = stats.consent_received - base_received;
        self.consent_prev = Some((stats.consent_sent, stats.consent_received));
        if sent > 0 {
            self.consent.push_back((now.0, sent, received));
        }
        if stats.local_candidate_type.is_some() {
            self.candidate = stats.local_candidate_type;
        }
        if stats.network.is_some() {
            self.network = stats.network;
        }
    }

    /// RTP packets lost and received since the last report; nothing while no audio flows.
    pub(super) fn rtp(&mut self, now: Millis, counts: RtpCounts) {
        if counts.lost + counts.received > 0 {
            self.rtp.push_back((now.0, counts.lost, counts.received));
        }
    }

    /// Re-rates at `now`; `Some` when the shown rating changed.
    pub(super) fn evaluate(&mut self, now: Millis) -> Option<Rated> {
        self.tick_gap(now);
        self.prune(now);
        let target = self.target();
        self.apply(now, target)
    }

    /// A heartbeat that is overdue counts at once, not only when it finally arrives.
    fn tick_gap(&mut self, now: Millis) {
        let Some(last) = self.last_arrival else {
            return;
        };
        let gap = now.0.saturating_sub(last);
        // Counted once while it lasts; its size is final when the heartbeat arrives, so the
        // shown delay does not tick up every second of an outage.
        if !self.gap_counted && gap > self.interval_ms + LATE_MARGIN_MS {
            self.note_lateness(now, Millis(gap - self.interval_ms));
        }
    }

    fn prune(&mut self, now: Millis) {
        let keep = |t: u64| t + WINDOW_MS > now.0;
        self.rtt.retain(|e| keep(e.0));
        self.late.retain(|e| keep(e.0));
        self.consent.retain(|e| keep(e.0));
        self.rtp.retain(|e| keep(e.0));
    }

    /// The p90 of the window, held up by the last two samples: a rise shows within two
    /// heartbeats, and one stray sample does not count.
    fn delay_ms(&self) -> u64 {
        let mut sorted: Vec<u64> = self.rtt.iter().map(|e| e.1).collect();
        sorted.sort_unstable();
        let rank = (sorted.len() * 9).div_ceil(10).saturating_sub(1);
        let p90 = sorted.get(rank).copied().unwrap_or(0);
        let mut recent = self.rtt.iter().rev().take(2).map(|e| e.1);
        let latest = recent.next().unwrap_or(0);
        let before = recent.next().unwrap_or(latest);
        p90.max(latest.min(before))
    }

    fn worst_lateness_ms(&self) -> u64 {
        self.late.iter().map(|e| e.1).max().unwrap_or(0)
    }

    fn consent_lost(&self) -> bool {
        let (sent, received) = self
            .consent
            .iter()
            .fold((0, 0), |a, e| (a.0 + e.1, a.1 + e.2));
        sent >= MIN_CONSENT_SENT && received * 100 < sent * 70
    }

    fn rtp_lost(&self) -> bool {
        let (lost, received) = self.rtp.iter().fold((0, 0), |a, e| (a.0 + e.1, a.1 + e.2));
        lost + received >= MIN_RTP_PACKETS && lost * 10 >= lost + received
    }

    /// The rating the window gives, before the hysteresis.
    fn target(&self) -> Rated {
        let delay = self.delay_ms();
        let late = self.late.len();
        let poor = |cause| Rated {
            quality: LinkQuality::Poor,
            cause: Some(cause),
        };
        if self.rtp_lost() {
            return poor(QualityCause::RtpLoss);
        }
        if self.consent_lost() {
            return poor(QualityCause::ConsentLoss);
        }
        if delay > POOR_ABOVE_MS {
            return poor(QualityCause::HighDelay);
        }
        if late >= 2 {
            return poor(QualityCause::LateHeartbeats);
        }
        if delay < GOOD_BELOW_MS && late == 0 {
            return Rated {
                quality: LinkQuality::Good,
                cause: None,
            };
        }
        let worst = delay.max(self.worst_lateness_ms());
        Rated {
            quality: LinkQuality::Slow {
                expected_delay_s: worst.div_ceil(1_000).max(1) as u32,
            },
            cause: Some(if delay >= GOOD_BELOW_MS {
                QualityCause::HighDelay
            } else {
                QualityCause::LateHeartbeats
            }),
        }
    }

    /// Worse applies at once, better only after it held for [`UPGRADE_HOLD_MS`].
    fn apply(&mut self, now: Millis, target: Rated) -> Option<Rated> {
        let worse = match (target.quality, self.shown.quality) {
            (a, b) if a == b => false,
            (LinkQuality::Poor, _) => true,
            (LinkQuality::Slow { .. }, LinkQuality::Good) => true,
            (
                LinkQuality::Slow {
                    expected_delay_s: t,
                },
                LinkQuality::Slow {
                    expected_delay_s: s,
                },
            ) => t > s,
            _ => false,
        };
        if worse {
            return self.adopt(target);
        }
        if target.quality == self.shown.quality || !self.is_better(target) {
            // Same class (the cause line stays as shown) or equally good: nothing to hold.
            self.better_since = None;
            return None;
        }
        let since = *self.better_since.get_or_insert(now.0);
        (now.0.saturating_sub(since) >= UPGRADE_HOLD_MS)
            .then(|| self.adopt(target))
            .flatten()
    }

    fn is_better(&self, target: Rated) -> bool {
        match (target.quality, self.shown.quality) {
            (LinkQuality::Good, LinkQuality::Good) => false,
            (LinkQuality::Good, _) => true,
            (LinkQuality::Slow { .. }, LinkQuality::Poor) => true,
            (
                LinkQuality::Slow {
                    expected_delay_s: t,
                },
                LinkQuality::Slow {
                    expected_delay_s: s,
                },
            ) => t < s,
            _ => false,
        }
    }

    fn adopt(&mut self, target: Rated) -> Option<Rated> {
        self.better_since = None;
        self.shown = target;
        Some(target)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    const IV: u64 = 5_000;

    fn q(m: &mut QualityModel, now: Millis) -> LinkQuality {
        m.evaluate(now);
        m.shown().quality
    }

    fn assert_slow(m: &mut QualityModel, now: Millis, seconds: u32) {
        assert_eq!(
            q(m, now),
            LinkQuality::Slow {
                expected_delay_s: seconds
            }
        );
    }

    /// One heartbeat round per interval with `rtt`, from `from` to `to`.
    fn beats(m: &mut QualityModel, from: Millis, to: Millis, rtt: Millis) {
        for t in (from.0..=to.0).step_by(IV as usize).map(Millis) {
            m.heartbeat_arrived(t);
            m.rtt(t, rtt);
            m.evaluate(t);
        }
    }

    // spec: link-supervision/quiet-night-on-a-good-network
    #[test]
    fn an_hour_of_fast_heartbeats_stays_good() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(3_600_000), Millis(100));
        assert_eq!(q(&mut m, Millis(3_600_000)), LinkQuality::Good);
        assert_eq!(m.shown().cause, None);
    }

    // spec: link-supervision/browser-without-ice-statistics
    #[test]
    fn heartbeats_alone_rate_the_link() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(60_000), Millis(100));
        beats(&mut m, Millis(65_000), Millis(80_000), Millis(1_500));
        assert_slow(&mut m, Millis(80_000), 2);
    }

    // spec: link-supervision/congested-mobile-cell
    #[test]
    fn a_round_trip_of_one_and_a_half_seconds_is_slow_within_two_heartbeats() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(60_000), Millis(100));
        beats(&mut m, Millis(65_000), Millis(70_000), Millis(1_500));
        let rated = m.shown();
        assert_eq!(
            rated.quality,
            LinkQuality::Slow {
                expected_delay_s: 2
            }
        );
        assert_eq!(rated.cause, Some(QualityCause::HighDelay));
    }

    // spec: link-supervision/congested-mobile-cell
    #[test]
    fn a_round_trip_above_two_seconds_is_poor() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(30_000), Millis(2_500));
        assert_eq!(q(&mut m, Millis(30_000)), LinkQuality::Poor);
    }

    #[test]
    fn one_late_heartbeat_is_slow_and_two_are_poor() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(30_000), Millis(100));
        // The next heartbeat comes 9 s after the last: 4 s late.
        m.heartbeat_arrived(Millis(39_000));
        assert_slow(&mut m, Millis(39_000), 4);
        assert_eq!(m.shown().cause, Some(QualityCause::LateHeartbeats));
        beats(&mut m, Millis(44_000), Millis(50_000), Millis(100));
        m.heartbeat_arrived(Millis(60_000));
        assert_eq!(q(&mut m, Millis(60_000)), LinkQuality::Poor);
    }

    #[test]
    fn a_gap_counts_while_it_lasts_and_once() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(30_000), Millis(100));
        // No heartbeat for 8 s: late on the tick already, still one late heartbeat on arrival.
        assert_slow(&mut m, Millis(38_000), 3);
        m.heartbeat_arrived(Millis(38_500));
        assert_slow(&mut m, Millis(38_500), 4);
    }

    #[test]
    fn consent_replies_below_seventy_percent_are_poor() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(30_000), Millis(100));
        let st = |sent, recv| IceStats {
            rtt_ms: None,
            consent_sent: sent,
            consent_received: recv,
            local_candidate_type: None,
            network: None,
        };
        m.ice(Millis(35_000), &st(5, 5));
        assert_eq!(q(&mut m, Millis(35_000)), LinkQuality::Good);
        m.ice(Millis(40_000), &st(10, 8));
        m.ice(Millis(45_000), &st(15, 9));
        assert_eq!(q(&mut m, Millis(45_000)), LinkQuality::Poor);
        assert_eq!(m.shown().cause, Some(QualityCause::ConsentLoss));
    }

    #[test]
    fn rtp_loss_of_ten_percent_is_poor_but_only_while_audio_flows() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(30_000), Millis(100));
        m.rtp(
            Millis(35_000),
            RtpCounts {
                lost: 0,
                received: 0,
            },
        );
        assert_eq!(q(&mut m, Millis(35_000)), LinkQuality::Good);
        m.rtp(
            Millis(40_000),
            RtpCounts {
                lost: 30,
                received: 250,
            },
        );
        assert_eq!(q(&mut m, Millis(40_000)), LinkQuality::Poor);
        assert_eq!(m.shown().cause, Some(QualityCause::RtpLoss));
    }

    #[test]
    fn ice_round_trips_and_types_are_taken_in() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(30_000), Millis(100));
        let st = IceStats {
            rtt_ms: Some(900),
            consent_sent: 0,
            consent_received: 0,
            local_candidate_type: Some(CandidateType::Relay),
            network: Some(NetworkType::Cellular),
        };
        m.heartbeat_arrived(Millis(35_000));
        m.ice(Millis(35_000), &st);
        m.heartbeat_arrived(Millis(40_000));
        m.ice(Millis(40_000), &st);
        assert_slow(&mut m, Millis(40_000), 1);
        assert_eq!(m.candidate, Some(CandidateType::Relay));
        assert_eq!(m.network, Some(NetworkType::Cellular));
    }

    // spec: link-supervision/short-recovery
    #[test]
    fn a_better_rating_applies_only_after_sixty_seconds() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(60_000), Millis(100));
        beats(&mut m, Millis(65_000), Millis(70_000), Millis(1_500));
        assert!(matches!(m.shown().quality, LinkQuality::Slow { .. }));
        // Fast again from 75 s: still slow 30 s later and until 60 s have passed.
        beats(&mut m, Millis(75_000), Millis(105_000), Millis(100));
        assert!(matches!(m.shown().quality, LinkQuality::Slow { .. }));
        beats(&mut m, Millis(110_000), Millis(130_000), Millis(100));
        assert!(matches!(m.shown().quality, LinkQuality::Slow { .. }));
        beats(&mut m, Millis(135_000), Millis(175_000), Millis(100));
        assert_eq!(m.shown().quality, LinkQuality::Good);
    }

    #[test]
    fn a_worse_rating_applies_at_once() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(30_000), Millis(100));
        beats(&mut m, Millis(35_000), Millis(40_000), Millis(3_500));
        assert_eq!(m.shown().quality, LinkQuality::Poor);
    }

    #[test]
    fn a_change_is_reported_once() {
        let mut m = QualityModel::new(Millis(IV));
        beats(&mut m, Millis(5_000), Millis(30_000), Millis(100));
        m.rtt(Millis(35_000), Millis(1_500));
        m.rtt(Millis(36_000), Millis(1_500));
        assert!(m.evaluate(Millis(36_000)).is_some());
        assert!(m.evaluate(Millis(36_500)).is_none());
    }
}
