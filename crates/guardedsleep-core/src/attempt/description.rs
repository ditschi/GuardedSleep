//! The session descriptions of the negotiation: the baby's offer and the parent's answer, who
//! accepts which, and the local ICE candidates.

use super::sdp::{check_local_audio_lines, read_remote_answer};
use super::{Attempt, AttemptEvent};
use crate::protocol::{IceCandidate, Role, SignalPayload};
use crate::time::MonoMs;

/// The kind of a session description: the baby offers, the parent answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SdpType {
    Offer,
    Answer,
}

impl SdpType {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            SdpType::Offer => "offer",
            SdpType::Answer => "answer",
        }
    }
}

/// A session description as the platform or the signaling hands it over.
#[derive(Clone, Copy)]
pub(crate) struct Description<'a> {
    pub(crate) kind: SdpType,
    pub(crate) sdp: &'a str,
}

// The SDP carries the DTLS fingerprint and candidate addresses: Debug prints only its type and length.
impl std::fmt::Debug for Description<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Description")
            .field("kind", &self.kind.as_str())
            .field("sdp_len", &self.sdp.len())
            .finish()
    }
}

impl<'a> Description<'a> {
    /// `None` for a type word that is neither `offer` nor `answer`.
    pub(crate) fn parse(sdp_type: &str, sdp: &'a str) -> Option<Self> {
        let kind = match sdp_type {
            "offer" => SdpType::Offer,
            "answer" => SdpType::Answer,
            _ => return None,
        };
        Some(Self { kind, sdp })
    }
}

/// A description that came from the peer's attempt `aid`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PeerDescription<'a> {
    pub(crate) aid: &'a str,
    pub(crate) description: Description<'a>,
}

impl Attempt {
    pub(crate) fn on_local_description(
        &mut self,
        now: MonoMs,
        description: Description<'_>,
    ) -> Vec<AttemptEvent> {
        self.life.now = now;
        let mut out = Vec::new();
        if !self.accepts_local_description(description.kind) {
            return out;
        }
        if let Some(key) = self.local_direction_violation(&description) {
            self.fail(key, &mut out);
            return out;
        }
        self.sdp.local = Some(description.sdp.to_owned());
        out.push(AttemptEvent::Signal(self.local_sdp_payload(&description)));
        self.try_start_pairing(&mut out);
        out
    }

    /// `None` rejects the SDP (wrong type, wrong or own `aid`, or one was already accepted); the
    /// caller must then not apply it to the peer connection.
    pub(crate) fn on_remote_description(
        &mut self,
        now: MonoMs,
        peer: PeerDescription<'_>,
    ) -> Option<Vec<AttemptEvent>> {
        self.life.now = now;
        if !self.accepts_remote_description(&peer) {
            return None;
        }
        let mut out = Vec::new();
        if let Err(key) = self.read_talk_line(&peer.description) {
            self.fail(key, &mut out);
            return Some(out);
        }
        self.sdp.remote_aid = Some(peer.aid.to_owned());
        self.sdp.remote = Some(peer.description.sdp.to_owned());
        self.try_start_pairing(&mut out);
        Some(out)
    }

    /// The baby offers and the parent answers, once.
    fn accepts_local_description(&self, kind: SdpType) -> bool {
        let own_kind = match self.cfg.role {
            Role::Baby => SdpType::Offer,
            Role::Parent => SdpType::Answer,
        };
        let open = !self.life.finished && self.sdp.local.is_none();
        open && kind == own_kind
    }

    /// The parent offers and the baby answers, once, from the expected peer attempt.
    fn accepts_remote_description(&self, peer: &PeerDescription<'_>) -> bool {
        let peer_kind = match self.cfg.role {
            Role::Parent => SdpType::Offer,
            Role::Baby => SdpType::Answer,
        };
        let open = !self.life.finished && self.sdp.remote.is_none();
        if !open || peer.description.kind != peer_kind {
            return false;
        }
        let aid = peer.aid;
        aid != self.cfg.own_aid && self.sdp.remote_aid.as_deref().is_none_or(|a| a == aid)
    }

    /// The failure key when the direction check is on and the local description breaks the rule.
    fn local_direction_violation(&self, description: &Description<'_>) -> Option<&'static str> {
        if !self.cfg.check_audio_directions {
            return None;
        }
        check_local_audio_lines(self.cfg.role, description.sdp).err()
    }

    fn local_sdp_payload(&self, description: &Description<'_>) -> SignalPayload {
        SignalPayload::Sdp {
            aid: self.cfg.own_aid.clone(),
            sdp_type: description.kind.as_str().to_owned(),
            sdp: description.sdp.to_owned(),
            re: match description.kind {
                SdpType::Offer => self.cfg.reply_to.clone(),
                // The answer names the offer it answers.
                SdpType::Answer => self.sdp.remote_aid.clone(),
            },
        }
    }

    /// Baby: the accepted answer decides whether this parent can talk, and it must not let the
    /// parent send on the monitoring line. A bad answer ends the attempt before it is applied.
    fn read_talk_line(&mut self, description: &Description<'_>) -> Result<(), &'static str> {
        if !self.cfg.check_audio_directions || self.cfg.role != Role::Baby {
            return Ok(());
        }
        self.sdp.talk_line = Some(read_remote_answer(description.sdp)?);
        Ok(())
    }

    /// Whether both SDPs were exchanged (offer and answer set).
    pub(crate) fn sdp_exchanged(&self) -> bool {
        self.sdp.local.is_some() && self.sdp.remote.is_some()
    }

    pub(crate) fn own_aid(&self) -> &str {
        &self.cfg.own_aid
    }

    pub(crate) fn remote_aid(&self) -> Option<&str> {
        self.sdp.remote_aid.as_deref()
    }

    /// Baby: whether the accepted remote answer lets the parent talk (its talk line is `sendonly`);
    /// `None` before the answer.
    pub(crate) fn talk_line_accepted(&self) -> Option<bool> {
        self.sdp.talk_line
    }

    /// Whether an ICE candidate carrying `aid` belongs to this attempt's remote side. Once the
    /// attempt is verified negotiation is over and further candidates are ignored.
    pub(crate) fn accepts_ice(&self, aid: &str) -> bool {
        !self.is_settled() && self.sdp.remote_aid.as_deref() == Some(aid)
    }

    pub(crate) fn on_local_ice(&mut self, candidate: IceCandidate) -> Vec<AttemptEvent> {
        if self.life.finished {
            return Vec::new();
        }
        vec![AttemptEvent::Signal(SignalPayload::Ice {
            aid: self.cfg.own_aid.clone(),
            candidate,
        })]
    }
}
