//! What the parent knows of the baby's noise event: the baby's id of the running event (for
//! re-reports).

use super::state::Link;
use crate::protocol::NoiseEventRef;

/// One `noise_alert` as the baby sent it: the level, whether it is a test and the event it names.
pub(super) struct AlertReport {
    pub(super) rms: f64,
    pub(super) probe: bool,
    pub(super) event: Option<NoiseEventRef>,
    pub(super) reopen: Option<bool>,
}

impl Link {
    /// Parent: the baby named its noise event; the latest one is the one a re-report may name.
    pub(super) fn note_peer_event_ref(&mut self, event: Option<NoiseEventRef>) {
        if let Some(event) = event {
            self.watch.peer_ref = Some(event);
        }
    }

    /// Whether a marked re-report names the latest full alarm's event, which still runs here. A
    /// marker with any other number is a new sound and handled as a normal alert.
    pub(super) fn is_known_re_report(&self, report: &AlertReport) -> bool {
        !report.probe
            && report.reopen == Some(true)
            && report.event.is_some()
            && report.event == self.watch.peer_ref
            && self
                .watch
                .event
                .as_ref()
                .is_some_and(|e| !e.is_test() && !e.expired(self.now))
    }
}
