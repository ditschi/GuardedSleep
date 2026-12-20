//! The gentle start (`one-quiet-rule`, design D2; core names keep `soft`): after Quiet ended at
//! its time, a new noise alert is gentle for a fixed 10 minutes.

use super::LinkAction;
use super::constants::SOFT_WINDOW_MS;
use super::event::{LinkEvent, emit};
use super::state::Link;

/// The running window of the gentle start; its length is fixed ([`SOFT_WINDOW_MS`]).
#[derive(Default)]
pub(super) struct SoftAlert {
    /// The end of the open window, on the core clock.
    pub(super) until: Option<u64>,
}

impl Link {
    /// Does a noise event that starts now begin soft?
    pub(super) fn soft_window_open(&self) -> bool {
        self.watch.soft.until.is_some_and(|until| self.now < until)
    }

    /// Quiet ended at its time: the window opens for [`SOFT_WINDOW_MS`].
    pub(super) fn open_soft_window(&mut self, out: &mut Vec<LinkAction>) {
        let until_ms = self.now.saturating_add(SOFT_WINDOW_MS);
        self.watch.soft.until = Some(until_ms);
        emit(out, LinkEvent::SoftWindowOpened { until_ms });
    }

    /// A pause started: it closes the open window and the platform is told, so a restart
    /// restores nothing. Only a later quiet end opens a new one. No event without a window.
    pub(super) fn close_soft_window(&mut self, out: &mut Vec<LinkAction>) {
        if self.watch.soft.until.take().is_some() {
            emit(out, LinkEvent::SoftWindowClosed);
        }
    }

    /// Parent: the window of an earlier run comes back after a restart; an end that has passed
    /// restores nothing.
    pub(super) fn on_restore_soft_window(&mut self, until_ms: u64) {
        if until_ms > self.now {
            self.watch.soft.until = Some(until_ms);
        }
    }
}
