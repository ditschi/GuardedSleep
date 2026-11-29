//! The peer's sessions as one device sees them: confirmed, candidates and retired.

use super::peers::PeerSession;
use super::session::SessionState;
use super::session_id::SessionId;
use super::window::SeqWindow;

impl SessionState {
    /// The peer's confirmed current session, if any.
    pub fn peer_session(&self) -> Option<SessionId> {
        self.peer.as_ref().map(|p| p.id)
    }

    /// The newest session seen but not confirmed: what an attacker that never gets an echo still
    /// knows (test support for a sender that seals to it anyway).
    #[cfg(any(test, feature = "testing"))]
    pub fn newest_candidate(&self) -> Option<SessionId> {
        self.candidates.newest().map(|c| c.id)
    }

    pub fn is_retired(&self, s: &SessionId) -> bool {
        self.retired.contains(s)
    }

    /// Retires a peer session for good; call after a `stop` from it was processed. If it is the
    /// confirmed session, the peer has none until a new one confirms.
    pub fn retire(&mut self, session: SessionId) {
        if self.is_current(session) {
            self.peer = None;
        }
        self.candidates.remove(session);
        self.retired.insert(session);
    }

    /// Whether `session` is the peer's confirmed current session.
    pub(super) fn is_current(&self, session: SessionId) -> bool {
        self.peer.as_ref().is_some_and(|p| p.id == session)
    }

    /// Makes `s` the confirmed session; the session it replaces belongs to a run that is over.
    pub(super) fn promote(&mut self, s: SessionId) {
        self.candidates.remove(s);
        if let Some(old) = self.peer.take() {
            self.retired.insert(old.id);
        }
        self.peer = Some(PeerSession {
            id: s,
            seqs: SeqWindow::new(),
        });
    }
}
