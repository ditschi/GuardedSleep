//! The local description: the baby's offer and the parent's answer.

use super::negotiation::SdpType;
use super::sdp::check_local_audio_lines;
use super::{Attempt, AttemptEvent};
use crate::protocol::{Role, SignalPayload};

impl Attempt {
    pub fn on_local_description(
        &mut self,
        now: u64,
        sdp_type: &str,
        sdp: &str,
    ) -> Vec<AttemptEvent> {
        self.life.now = now;
        let mut out = Vec::new();
        let Some(kind) = SdpType::parse(sdp_type) else {
            return out;
        };
        if !self.accepts_local_description(kind) {
            return out;
        }
        if let Some(key) = self.local_direction_violation(sdp) {
            self.fail(key, &mut out);
            return out;
        }
        self.sdp.local = Some(sdp.to_owned());
        out.push(AttemptEvent::Signal(self.local_sdp_payload(kind, sdp)));
        self.try_start_pairing(&mut out);
        out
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

    /// The failure key when the direction check is on and the local `sdp` breaks the rule.
    fn local_direction_violation(&self, sdp: &str) -> Option<&'static str> {
        if !self.cfg.check_audio_directions {
            return None;
        }
        check_local_audio_lines(self.cfg.role, sdp).err()
    }

    fn local_sdp_payload(&self, kind: SdpType, sdp: &str) -> SignalPayload {
        SignalPayload::Sdp {
            aid: self.cfg.own_aid.clone(),
            sdp_type: kind.as_str().to_owned(),
            sdp: sdp.to_owned(),
            re: match kind {
                SdpType::Offer => self.cfg.reply_to.clone(),
                SdpType::Answer => None,
            },
        }
    }
}
