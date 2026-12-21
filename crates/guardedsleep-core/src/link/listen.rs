//! The one Listen of the parent (`one-quiet-rule` D3): a single core timer of [`LISTEN_MS`] that
//! starts with the Listen button or a talk release, is extended by "+1 min" without a cap, and
//! ends silently by itself. The platforms show `LinkEvent::ListenUntil` and never count time.

use super::LinkAction;
use super::constants::LISTEN_MS;
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::protocol::DataMessage;

impl Link {
    /// Parent: Listen on or Stop. A start runs [`LISTEN_MS`]; a Listen that already runs keeps its
    /// end (use [`Self::on_extend_listen`] for more time). Listening is a reaction, no
    /// acknowledge: a running alert goes on.
    pub(super) fn on_set_listen(&mut self, enabled: bool, out: &mut Vec<LinkAction>) {
        if !enabled {
            self.watch.listen_until = None;
            self.watch.listen_intent = false;
            self.send_app(&DataMessage::Listen { enabled }, out);
            return;
        }
        self.end_test_by_reaction(out);
        if !self.watch.listen_intent {
            self.begin_listen(self.now.saturating_add(LISTEN_MS), out);
        }
        self.send_app(&DataMessage::Listen { enabled }, out);
    }

    /// Parent: "+1 min" adds [`LISTEN_MS`] to the end of the running Listen.
    pub(super) fn on_extend_listen(&mut self, out: &mut Vec<LinkAction>) {
        let Some(until) = self.watch.listen_until.filter(|_| self.watch.listen_intent) else {
            return;
        };
        let until_ms = until.saturating_add(LISTEN_MS);
        self.watch.listen_until = Some(until_ms);
        emit(out, LinkEvent::ListenUntil { until_ms });
    }

    /// Parent: a talk was released. It starts the same Listen when none runs; one that runs ends
    /// at the later of its end and the release plus [`LISTEN_MS`].
    pub(super) fn listen_after_talk(&mut self, out: &mut Vec<LinkAction>) {
        if !self.live_verified() {
            return;
        }
        let until_ms = self.now.saturating_add(LISTEN_MS);
        if self.watch.listen_intent {
            let until_ms = until_ms.max(self.watch.listen_until.unwrap_or(0));
            self.watch.listen_until = Some(until_ms);
            emit(out, LinkEvent::ListenUntil { until_ms });
            return;
        }
        self.begin_listen(until_ms, out);
        // The parent screen learns of a Listen it did not start itself.
        emit(out, LinkEvent::ListenChanged { enabled: true });
        self.send_app(&DataMessage::Listen { enabled: true }, out);
    }

    fn begin_listen(&mut self, until_ms: u64, out: &mut Vec<LinkAction>) {
        self.watch.listen_intent = true;
        self.watch.listen_until = Some(until_ms);
        if let Some(e) = self.watch.event.as_mut() {
            e.listened = true;
        }
        emit(out, LinkEvent::ListenUntil { until_ms });
    }

    /// The Listen ran out of time: it goes off silently, for the baby and the parent screens.
    pub(super) fn end_listen(&mut self, out: &mut Vec<LinkAction>) {
        self.watch.listen_until = None;
        if self.watch.listen_intent {
            self.watch.listen_intent = false;
            self.send_app(&DataMessage::Listen { enabled: false }, out);
            emit(out, LinkEvent::ListenChanged { enabled: false });
        }
    }

    /// Ends a Listen whose time has passed. A running talk holds it: the release re-arms it.
    pub(super) fn listen_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        if self.watch.listen_until.is_some_and(|u| now >= u) && !self.parent_talking() {
            self.end_listen(out);
        }
    }
}
