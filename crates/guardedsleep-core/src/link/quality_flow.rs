//! The link's side of the rating: what feeds the model (`quality.rs`) and when its changes go
//! out. The parent rates; the baby only passes the path types on in its status.

use super::LinkAction;
use super::event::{LinkEvent, emit};
use super::quality::{IceStats, LinkQuality, QualityModel, RtpCounts};
use super::state::Link;
use crate::protocol::Role;
use crate::time::DurationMs;

impl Link {
    /// The platform's ICE statistics of the live attempt; another attempt's are dropped.
    pub(super) fn on_ice_stats(
        &mut self,
        attempt: u32,
        stats: &IceStats,
        out: &mut Vec<LinkAction>,
    ) {
        if self.live_mut(attempt).is_none() {
            return;
        }
        if self.cfg.role == Role::Parent {
            self.quality.ice(self.clock(), stats);
            return;
        }
        if stats.local_candidate_type.is_some() {
            self.audio.local_candidate = stats.local_candidate_type;
        }
        if stats.network.is_some() {
            self.audio.network = stats.network;
        }
        self.flush_status(out);
    }

    /// RTP loss counts only where the audio arrives: at the parent.
    pub(super) fn on_rtp_stats(&mut self, attempt: u32, counts: RtpCounts) {
        if self.cfg.role == Role::Parent && self.live_mut(attempt).is_some() {
            self.quality.rtp(self.clock(), counts);
        }
    }

    /// The round-trip time of a heartbeat the live attempt measured.
    pub(super) fn on_heartbeat_rtt(&mut self, rtt: DurationMs) {
        if self.cfg.role == Role::Parent {
            self.quality.rtt(self.clock(), rtt);
        }
    }

    /// A heartbeat of the baby arrived.
    pub(super) fn quality_heartbeat(&mut self) {
        if self.cfg.role == Role::Parent {
            self.quality.heartbeat_arrived(self.clock());
        }
    }

    /// Re-rates the verified link and reports a change.
    pub(super) fn rate_link(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent || !self.live_verified() {
            return;
        }
        if let Some(rated) = self.quality.evaluate(self.clock()) {
            self.emit_quality(rated.quality, rated.cause, out);
        }
    }

    /// A new attempt, or none: the window starts over. A rating that was not `good` goes back to
    /// it, so the screen never shows a verdict about a link that is gone.
    pub(super) fn reset_quality(&mut self, out: &mut Vec<LinkAction>) {
        if self.cfg.role != Role::Parent {
            return;
        }
        let was_rated = self.quality.shown().quality != LinkQuality::Good;
        self.quality = QualityModel::new(DurationMs::new(self.cfg.heartbeat_interval_ms));
        if was_rated {
            self.emit_quality(LinkQuality::Good, None, out);
        }
    }

    fn emit_quality(
        &self,
        quality: LinkQuality,
        cause: Option<super::quality::QualityCause>,
        out: &mut Vec<LinkAction>,
    ) {
        let peer = self.watch.peer_status.as_ref();
        emit(
            out,
            LinkEvent::QualityChanged {
                quality,
                cause,
                candidate: self
                    .quality
                    .candidate
                    .or(peer.and_then(|s| s.local_candidate)),
                network: self.quality.network.or(peer.and_then(|s| s.network)),
            },
        );
    }
}
