//! What the parent knows of the baby's noise event and the hub-side readers of a link: the
//! baby's id of the running event (for re-reports) and the small accessors the hub uses.

use super::LinkAction;
use super::state::Link;
use crate::protocol::{DataMessage, NoiseEventRef};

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
