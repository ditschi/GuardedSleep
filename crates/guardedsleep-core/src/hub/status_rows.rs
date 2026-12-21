//! The status the hub tells the platform: one state per saved parent link, with the row rules of
//! `baby-parent-devices-list` (design D2).

use super::*;

impl BabyHub {
    /// Tells the platform when the number of connected parents or a link's state changed.
    pub(super) fn emit_status(&mut self, now: u64, out: &mut Vec<HubAction>) {
        let links: Vec<HubLinkStatus> = self
            .links
            .iter()
            .enumerate()
            .filter_map(|(i, l)| l.as_ref().map(|l| (i, l)))
            .filter(|(_, l)| !l.is_tombstone())
            .map(|(i, l)| {
                let id = LinkId(u8::try_from(i).unwrap_or(u8::MAX));
                HubLinkStatus {
                    link: id,
                    state: self.row_state(id, l, now),
                    manager: l.is_manager(),
                }
            })
            .collect();
        let connected = links
            .iter()
            .filter(|l| l.state == HubLinkState::Connected)
            .count();
        let status = HubStatus {
            connected: u8::try_from(connected).unwrap_or(u8::MAX),
            total: u8::try_from(links.len()).unwrap_or(u8::MAX),
            links,
        };
        if self.last_status.as_ref() != Some(&status) {
            self.last_status = Some(status.clone());
            out.push(HubAction::Emit {
                event: HubEvent::Status { status },
            });
        }
    }
}

impl BabyHub {
    /// The one state a parent device row shows (`baby-parent-devices-list`, design D2): connected,
    /// then places full, then allowed, then released, then the link's own state. A probe of a
    /// released link is not an allowed window, and a child-state lease never changes a row.
    fn row_state(&self, id: LinkId, link: &Link, now: u64) -> HubLinkState {
        let own = link_state(link);
        if own == HubLinkState::Connected {
            return own;
        }
        if self.running && self.places_full_for(id, now) {
            return HubLinkState::PlacesFull;
        }
        if self.grace.is_released(id) {
            return if self.grace.rejoin_open(At(now)) {
                HubLinkState::Allowed
            } else {
                HubLinkState::Released
            };
        }
        own
    }
}

/// A link that is not connected and met a device without its pin needs the pairing again.
pub(super) fn link_state(link: &Link) -> HubLinkState {
    let mut state = link.status().map(|s| s.state);
    // A verified attempt whose parent is not proven yet holds no place and is not connected.
    if state == Some(LinkState::Connected) && !link.peer_open() {
        state = Some(LinkState::Connecting);
    }
    if link.pin_mismatch() && state != Some(LinkState::Connected) {
        return HubLinkState::NeedsPairAgain;
    }
    state_of(state)
}

fn state_of(state: Option<LinkState>) -> HubLinkState {
    match state {
        None | Some(LinkState::Stopped) => HubLinkState::Stopped,
        Some(LinkState::Connecting) => HubLinkState::Waiting,
        Some(LinkState::Connected) => HubLinkState::Connected,
        Some(LinkState::Reconnecting) => HubLinkState::Recovering,
        Some(LinkState::PeerStopped) => HubLinkState::PeerStopped,
        Some(LinkState::FailedNeedsUser) => HubLinkState::Failed,
    }
}
