//! What the baby's hub reads of a parent link: the latest event, the microphone wish, whether the
//! parent is open and trusted, and the way to send it a message.

use super::LinkAction;
use super::state::Link;
use crate::protocol::{DataMessage, NoiseEventRef};

impl Link {
    /// Hub: the id of the noise event that started last.
    pub(crate) fn current_event(&self) -> Option<NoiseEventRef> {
        self.audio.event
    }

    /// Hub: whether this link's own rules want its audio open right now.
    pub(crate) fn mic_wanted(&self) -> bool {
        self.audio.mic_enabled
    }

    /// Hub: a trusted, open connection to the parent.
    ///
    /// A baby counts the parent only after its proof or first pin passed on this attempt: an
    /// attempt that is verified at the DTLS level holds no place yet (`baby-hub-five-parents`).
    pub(crate) fn peer_open(&self) -> bool {
        self.live_verified() && self.parent_proven()
    }

    /// Hub: the actions that send `msg` to the parent, none if no trusted connection is open.
    pub(crate) fn message_to_parent(&self, msg: &DataMessage) -> Vec<LinkAction> {
        let mut out = Vec::new();
        if self.live_verified() {
            self.send_app(msg, &mut out);
        }
        out
    }
}
