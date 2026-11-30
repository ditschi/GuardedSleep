//! The state of the negotiation, as the owner reads it, and the local ICE candidates.

use super::{Attempt, AttemptEvent};
use crate::protocol::{IceCandidate, SignalPayload};

/// The kind of a session description: the baby offers, the parent answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SdpType {
    Offer,
    Answer,
}

impl SdpType {
    pub(super) fn parse(word: &str) -> Option<SdpType> {
        match word {
            "offer" => Some(SdpType::Offer),
            "answer" => Some(SdpType::Answer),
            _ => None,
        }
    }

    pub(super) fn as_str(self) -> &'static str {
        match self {
            SdpType::Offer => "offer",
            SdpType::Answer => "answer",
        }
    }
}

impl Attempt {
    /// Whether both SDPs were exchanged (offer and answer set).
    pub fn sdp_exchanged(&self) -> bool {
        self.sdp.local.is_some() && self.sdp.remote.is_some()
    }

    pub fn remote_aid(&self) -> Option<&str> {
        self.sdp.remote_aid.as_deref()
    }

    /// Baby: whether the accepted remote answer lets the parent talk (its talk line is `sendonly`);
    /// `None` before the answer.
    pub fn talk_line_accepted(&self) -> Option<bool> {
        self.sdp.talk_line
    }

    /// Whether an ICE candidate carrying `aid` belongs to this attempt's remote side. Once the
    /// attempt is verified negotiation is over and further candidates are ignored.
    pub fn accepts_ice(&self, aid: &str) -> bool {
        !self.is_settled() && self.sdp.remote_aid.as_deref() == Some(aid)
    }

    pub fn on_local_ice(&mut self, candidate: IceCandidate) -> Vec<AttemptEvent> {
        if self.life.finished {
            return Vec::new();
        }
        vec![AttemptEvent::Signal(SignalPayload::Ice {
            aid: self.cfg.own_aid.clone(),
            candidate,
        })]
    }
}
