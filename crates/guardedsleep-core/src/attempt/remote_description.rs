//! The remote description: the parent's offer and the baby's answer.

use super::negotiation::SdpType;
use super::sdp::read_remote_answer;
use super::{Attempt, AttemptEvent};
use crate::protocol::Role;

impl Attempt {
    /// `None` rejects the SDP (wrong type, wrong or own `aid`, or one was already accepted); the
    /// caller must then not apply it to the peer connection.
    pub fn on_remote_description(
        &mut self,
        now: u64,
        aid: &str,
        sdp_type: &str,
        sdp: &str,
    ) -> Option<Vec<AttemptEvent>> {
        self.life.now = now;
        let kind = SdpType::parse(sdp_type)?;
        if !self.accepts_remote_description(aid, kind) {
            return None;
        }
        let mut out = Vec::new();
        if let Err(key) = self.read_talk_line(sdp) {
            self.fail(key, &mut out);
            return Some(out);
        }
        self.sdp.remote_aid = Some(aid.to_owned());
        self.sdp.remote = Some(sdp.to_owned());
        self.try_start_pairing(&mut out);
        Some(out)
    }

    /// The parent offers and the baby answers, once, from the expected peer attempt.
    fn accepts_remote_description(&self, aid: &str, kind: SdpType) -> bool {
        let peer_kind = match self.cfg.role {
            Role::Parent => SdpType::Offer,
            Role::Baby => SdpType::Answer,
        };
        let open = !self.life.finished && self.sdp.remote.is_none();
        if !open || kind != peer_kind {
            return false;
        }
        aid != self.cfg.own_aid && self.sdp.remote_aid.as_deref().is_none_or(|a| a == aid)
    }

    /// Baby: the accepted answer decides whether this parent can talk, and it must not let the
    /// parent send on the monitoring line. A bad answer ends the attempt before it is applied.
    fn read_talk_line(&mut self, sdp: &str) -> Result<(), &'static str> {
        if !self.cfg.check_audio_directions || self.cfg.role != Role::Baby {
            return Ok(());
        }
        self.sdp.talk_line = Some(read_remote_answer(sdp)?);
        Ok(())
    }
}
