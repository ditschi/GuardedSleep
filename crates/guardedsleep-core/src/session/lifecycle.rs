//! How a session ends: losing the link, failing, closing.

use super::output::emit_state;
use super::{Action, Session, SessionEvent, SessionState};
use crate::protocol::Role;

impl Session {
    pub(super) fn on_close(&mut self, out: &mut Vec<Action>) {
        self.finished = true;
        out.push(Action::CloseTransport);
        emit_state(out, SessionState::Closed);
    }

    /// Parent: the baby unit is unreachable; reported once.
    pub(super) fn link_lost(&mut self, reason: &str, out: &mut Vec<Action>) {
        if self.cfg.role == Role::Parent && !self.link_lost {
            self.link_lost = true;
            out.push(Action::Emit {
                event: SessionEvent::LinkLost {
                    reason: reason.to_owned(),
                },
            });
        }
    }

    pub(super) fn fail(&mut self, reason: &str, out: &mut Vec<Action>) {
        if self.attempt.is_verified() {
            self.link_lost(reason, out);
        }
        self.finished = true;
        out.push(Action::Emit {
            event: SessionEvent::Failed {
                reason: reason.to_owned(),
            },
        });
        emit_state(out, SessionState::Failed);
        out.push(Action::CloseTransport);
    }
}
