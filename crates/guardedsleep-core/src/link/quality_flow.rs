//! The wiring of the quality model and of the baby's send-leak and resume checks
//! (`quiet-link-no-rtp`). The decisions live in `quality.rs`; this only feeds and reports.
// aihealth: disable=primitive_obsession -- the inputs are single platform readings (kbit/s, fraction, ms) passed straight to the model

use super::LinkAction;
use super::LinkInput;
use super::event::{LinkEvent, emit};
use super::group::Group;
use super::quality::{IceStats, LinkQuality, QualityModel, QualityRating};
use super::routing_probe as probe;
use super::state::Link;
use crate::protocol::{CandidateType, NetworkType};

/// 10 hours of sending at 1 kbit/s is 4.5 MB.
const MB_PER_NIGHT_PER_KBPS_X10: u64 = 45;

/// What the quality wiring remembers between inputs.
pub(super) struct QualityFlow {
    pub(super) model: QualityModel,
    shown: QualityRating,
}

impl QualityFlow {
    pub(super) fn new(heartbeat_interval_ms: u64) -> Self {
        Self {
            model: QualityModel::new(heartbeat_interval_ms),
            shown: QualityRating {
                quality: LinkQuality::Good,
                cause: None,
            },
        }
    }
}

/// The baby's facts the core reports to the parent in its status.
#[derive(Default)]
pub(super) struct BabyLinkFacts {
    pub(super) candidate: Option<CandidateType>,
    pub(super) network: Option<NetworkType>,
    pub(super) leak_kbps: Option<u32>,
    pub(super) leak_noticed: bool,
    pub(super) resume_failures: u8,
}

impl Link {
    /// A new proven link starts a new rating.
    pub(super) fn reset_quality(&mut self, out: &mut Vec<LinkAction>) {
        self.quality.model = QualityModel::new(self.cfg.heartbeat_interval_ms);
        self.report_quality(out);
    }

    /// A heartbeat of the peer; `rtt_ms` is set when it acknowledged one of ours.
    pub(super) fn quality_heartbeat(&mut self, rtt_ms: Option<u64>) {
        self.quality.model.on_heartbeat(self.now);
        if let Some(rtt) = rtt_ms {
            self.quality.model.on_rtt(self.now, rtt);
        }
    }

    /// The round-trip time the live attempt measured last.
    pub(super) fn live_rtt_ms(&self) -> Option<u64> {
        self.flow
            .live
            .as_ref()
            .and_then(|l| l.attempt.last_rtt_ms())
    }

    pub(super) fn on_ice_stats(
        &mut self,
        attempt: u32,
        stats: &IceStats,
        out: &mut Vec<LinkAction>,
    ) {
        if self.live_mut(attempt).is_none() || !self.live_verified() {
            return;
        }
        self.quality.model.on_ice_stats(self.now, stats);
        let facts = &mut self.baby_facts;
        facts.candidate = stats.local_candidate_type.or(facts.candidate);
        facts.network = stats.network.or(facts.network);
        self.flush_status(out);
    }

    pub(super) fn on_rtp_loss(&mut self, fraction: f64) {
        if self.live_verified() {
            self.quality.model.on_rtp_loss(self.now, fraction);
        }
    }

    /// The attempt-group inputs of the quality model; anything else is not for this group.
    pub(super) fn quality_input(&mut self, input: LinkInput, out: &mut Vec<LinkAction>) {
        match input {
            LinkInput::IceStats { attempt, stats } => self.on_ice_stats(attempt, &stats, out),
            LinkInput::RtpLoss { fraction } => self.on_rtp_loss(fraction),
            _ => probe::ignored(Group::Attempt),
        }
    }

    /// Emits the rating when it differs from the last one shown.
    pub(super) fn report_quality(&mut self, out: &mut Vec<LinkAction>) {
        let rating = if self.live_verified() {
            self.quality.model.rating(self.now)
        } else {
            QualityRating {
                quality: LinkQuality::Good,
                cause: None,
            }
        };
        if rating != self.quality.shown {
            self.quality.shown = rating;
            emit(
                out,
                LinkEvent::QualityChanged {
                    quality: rating.quality,
                    cause: rating.cause,
                },
            );
        }
    }

    /// Baby: the sender kept sending while it should not. One notice per run, and the parent
    /// hears it in the status.
    pub(super) fn on_quiet_send_leak(&mut self, kbps: u32, out: &mut Vec<LinkAction>) {
        self.baby_facts.leak_kbps = Some(kbps);
        if !self.baby_facts.leak_noticed {
            self.baby_facts.leak_noticed = true;
            let mb = u64::from(kbps) * MB_PER_NIGHT_PER_KBPS_X10 / 10;
            emit(
                out,
                LinkEvent::QuietSendLeak {
                    kbps,
                    mb_per_night: u32::try_from(mb).unwrap_or(u32::MAX),
                },
            );
        }
        self.flush_status(out);
    }

    /// Baby: no packet flowed after the microphone was attached. The first failure attaches once
    /// more; the second tells the parent that no sound arrives.
    pub(super) fn on_audio_resume_failed(&mut self, out: &mut Vec<LinkAction>) {
        self.baby_facts.resume_failures = self.baby_facts.resume_failures.saturating_add(1);
        match self.baby_facts.resume_failures {
            1 => out.push(LinkAction::SetMicEnabled { enabled: true }),
            2 => self.flush_status(out),
            _ => {}
        }
    }
}
