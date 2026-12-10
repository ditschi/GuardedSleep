//! The soft alert window (`rework-noise-alerting`, design D5 and D6): after a pause ended
//! through quiet, a new noise alert is soft for a while, and the parent can switch that off or
//! choose the length.

use super::LinkAction;
use super::constants::{SOFT_WINDOW_CHOICES_MS, SOFT_WINDOW_MS};
use super::event::{LinkEvent, emit};
use super::state::Link;

/// The setting and the running window of the soft alert.
pub(super) struct SoftAlert {
    enabled: bool,
    window_ms: u64,
    /// The end of the open window, on the core clock.
    pub(super) until: Option<u64>,
}

impl Default for SoftAlert {
    /// On, with a window of 10 minutes.
    fn default() -> Self {
        SoftAlert {
            enabled: true,
            window_ms: SOFT_WINDOW_MS,
            until: None,
        }
    }
}

impl Link {
    /// Does a noise event that starts now begin soft?
    pub(super) fn soft_window_open(&self) -> bool {
        let soft = &self.watch.soft;
        soft.enabled && soft.until.is_some_and(|until| self.now < until)
    }

    /// A pause ended through quiet: the window opens for the chosen time, if the setting is on.
    pub(super) fn open_soft_window(&mut self, out: &mut Vec<LinkAction>) {
        let until_ms = self.now.saturating_add(self.watch.soft.window_ms);
        if self.watch.soft.enabled {
            self.watch.soft.until = Some(until_ms);
            emit(out, LinkEvent::SoftWindowOpened { until_ms });
        }
    }

    /// A pause started: it closes the open window and the platform is told, so a restart
    /// restores nothing. Only a later quiet end opens a new one. No event without a window.
    pub(super) fn close_soft_window(&mut self, out: &mut Vec<LinkAction>) {
        if self.watch.soft.until.take().is_some() {
            emit(out, LinkEvent::SoftWindowClosed);
        }
    }

    /// Parent: the setting. A window that is not one of the choices is ignored (the UI offers
    /// only the choices; this is the second line of defence). Switching off closes the window.
    pub(super) fn on_set_soft_alert(&mut self, enabled: bool, window_ms: u64) {
        if !SOFT_WINDOW_CHOICES_MS.contains(&window_ms) {
            return;
        }
        let soft = &mut self.watch.soft;
        soft.enabled = enabled;
        soft.window_ms = window_ms;
        if !enabled {
            soft.until = None;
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
