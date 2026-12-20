//! The child state from both parent sides and the baby's intake (`one-quiet-rule` D5,
//! `link-supervision` "Child state messages"). The holder parent sends `child_state` (start,
//! refresh every 20 s, end) and hears `child_state_result`; the other parent hears
//! `child_state_other`, answers `child_state_seen` and ends the state after 90 s of silence. The
//! baby's link only takes the holder's messages in (pinned, trusted, at most one a second) and
//! leaves them for the hub, which owns the lease (`crate::hub`).

use super::LinkAction;
use super::constants::{CHILD_STATE_RATE_MS, CHILD_STATE_REFRESH_MS, CHILD_STATE_STALE_MS};
use super::event::{LinkEvent, emit};
use super::state::Link;
use crate::protocol::{ChildStateMode, ChildStateReason, DataMessage};

/// A child state message of a parent that the baby's hub has not taken yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ChildInbound {
    State {
        id: u64,
        mode: ChildStateMode,
        lease_ms: u64,
        reason: Option<ChildStateReason>,
    },
    Seen {
        id: u64,
    },
}

/// What the baby's link keeps for its hub.
#[derive(Default)]
pub(super) struct ChildIntake {
    pub(super) inbound: Option<ChildInbound>,
    /// When the last `child_state` was taken (the limit is one a second per link).
    last_at: Option<u64>,
    /// Messages dropped for their size or their rate, until the hub takes the count.
    dropped: u32,
}

/// The state this parent holds: what it sends again after a link-up and every 20 s.
struct Holding {
    id: u64,
    mode: ChildStateMode,
    last_sent: u64,
}

/// The state the other parent holds, as the hub told this parent.
struct PeerChild {
    mode: ChildStateMode,
    name: String,
    last_at: u64,
}

/// The parent's side of the child state.
#[derive(Default)]
pub(super) struct ChildWatch {
    next_id: u64,
    holding: Option<Holding>,
    peer: Option<PeerChild>,
}

impl Link {
    /// Baby hub member: a parent's child state message. Only a pinned, trusted link counts, only
    /// the holder's reasons pass, and more than one `child_state` a second is dropped and counted.
    pub(super) fn on_peer_child_state(&mut self, msg: DataMessage) {
        if !self.peer_trusted() {
            return;
        }
        match msg {
            DataMessage::ChildState {
                id,
                mode,
                lease_ms,
                reason,
            } => {
                if matches!(
                    reason,
                    Some(ChildStateReason::Lost | ChildStateReason::Unconfirmed)
                ) {
                    return;
                }
                let intake = &mut self.audio.child;
                if intake
                    .last_at
                    .is_some_and(|t| self.now.saturating_sub(t) < CHILD_STATE_RATE_MS)
                {
                    intake.dropped = intake.dropped.saturating_add(1);
                    return;
                }
                intake.last_at = Some(self.now);
                intake.inbound = Some(ChildInbound::State {
                    id,
                    mode,
                    lease_ms,
                    reason,
                });
            }
            DataMessage::ChildStateSeen { id } => {
                self.audio.child.inbound = Some(ChildInbound::Seen { id });
            }
            _ => {}
        }
    }

    /// Baby hub member: a frame over the size limit counts as dropped.
    pub(super) fn count_oversize_child_state(&mut self, text: &str) {
        if self.peer_trusted() && crate::protocol::is_oversize_child_state(text) {
            let intake = &mut self.audio.child;
            intake.dropped = intake.dropped.saturating_add(1);
        }
    }

    /// Hub: the child state message this link received, once.
    pub(crate) fn take_child_inbound(&mut self) -> Option<ChildInbound> {
        self.audio.child.inbound.take()
    }

    /// Hub: the messages this link dropped since the last call.
    pub(crate) fn take_child_dropped(&mut self) -> u32 {
        std::mem::take(&mut self.audio.child.dropped)
    }

    /// Parent: "I'm with the child" (`Visit` or `Stay`). A repeat is a confirmation.
    pub(super) fn on_start_child_state(&mut self, mode: ChildStateMode, out: &mut Vec<LinkAction>) {
        if !matches!(mode, ChildStateMode::Visit | ChildStateMode::Stay) {
            return;
        }
        let child = &mut self.watch.child;
        child.next_id = child.next_id.saturating_add(1);
        let id = child.next_id;
        child.holding = Some(Holding {
            id,
            mode,
            last_sent: self.now,
        });
        if !self.send_holding(mode, out) {
            emit(
                out,
                LinkEvent::ChildStateResult {
                    id,
                    delivered: false,
                    nobody_else: false,
                    held: false,
                    ask: false,
                    other_name: String::new(),
                },
            );
        }
    }

    /// Parent: the holder ends its state (`Ended` or `Stopped`).
    pub(super) fn on_end_child_state(
        &mut self,
        reason: ChildStateReason,
        out: &mut Vec<LinkAction>,
    ) {
        if !matches!(reason, ChildStateReason::Ended | ChildStateReason::Stopped) {
            return;
        }
        let Some(h) = self.watch.child.holding.take() else {
            return;
        };
        self.send_app(
            &DataMessage::ChildState {
                id: h.id,
                mode: ChildStateMode::End,
                lease_ms: 0,
                reason: Some(reason),
            },
            out,
        );
    }

    fn send_holding(&mut self, mode: ChildStateMode, out: &mut Vec<LinkAction>) -> bool {
        let Some(id) = self.watch.child.holding.as_ref().map(|h| h.id) else {
            return false;
        };
        self.send_app(
            &DataMessage::ChildState {
                id,
                mode,
                lease_ms: CHILD_STATE_STALE_MS,
                reason: None,
            },
            out,
        )
    }

    /// Parent: the link is trusted again; the holder tells the hub again, which forgot the state
    /// if it restarted (and takes a repeat for a confirmation otherwise).
    pub(super) fn child_state_link_up(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        let Some(h) = self.watch.child.holding.as_mut() else {
            return;
        };
        h.last_sent = now;
        let mode = h.mode;
        self.send_holding(mode, out);
    }

    /// Parent: the refresh every 20 s, and the end of the other parent's state after 90 s without
    /// a word from the hub.
    pub(super) fn child_state_housekeeping(&mut self, out: &mut Vec<LinkAction>) {
        let now = self.now;
        if let Some(h) = self.watch.child.holding.as_mut()
            && now.saturating_sub(h.last_sent) >= CHILD_STATE_REFRESH_MS
        {
            h.last_sent = now;
            let id = h.id;
            self.send_app(
                &DataMessage::ChildState {
                    id,
                    mode: ChildStateMode::Refresh,
                    lease_ms: CHILD_STATE_STALE_MS,
                    reason: None,
                },
                out,
            );
        }
        if self
            .watch
            .child
            .peer
            .as_ref()
            .is_some_and(|p| now.saturating_sub(p.last_at) >= CHILD_STATE_STALE_MS)
        {
            self.end_peer_child(Some(ChildStateReason::Lost), out);
        }
    }

    /// Parent: this phone's own link was lost; what the hub said of the other parent is not known
    /// to hold any more (the hub tells again when the link is open).
    pub(super) fn child_state_link_lost(&mut self, out: &mut Vec<LinkAction>) {
        self.end_peer_child(Some(ChildStateReason::Lost), out);
    }

    fn end_peer_child(&mut self, reason: Option<ChildStateReason>, out: &mut Vec<LinkAction>) {
        if self.watch.child.peer.take().is_some() {
            emit(
                out,
                LinkEvent::OtherChildState {
                    mode: ChildStateMode::None,
                    name: String::new(),
                    reason,
                },
            );
        }
    }

    /// Parent: the hub's word on the state this parent holds.
    pub(super) fn on_child_state_result(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        let DataMessage::ChildStateResult {
            id,
            delivered,
            nobody_else,
            held,
            ask,
            other_name,
        } = msg
        else {
            return;
        };
        let child = &mut self.watch.child;
        if child.holding.as_ref().is_none_or(|h| h.id != id) {
            return;
        }
        // The first holder wins: a refused start holds nothing.
        if held {
            child.holding = None;
        }
        emit(
            out,
            LinkEvent::ChildStateResult {
                id,
                delivered,
                nobody_else,
                held,
                ask,
                other_name,
            },
        );
    }

    /// Parent: the hub relays the other parent's state (or none).
    pub(super) fn on_other_child_state(&mut self, msg: DataMessage, out: &mut Vec<LinkAction>) {
        let DataMessage::ChildStateOther {
            id,
            mode,
            reason,
            name,
            ..
        } = msg
        else {
            return;
        };
        let now = self.now;
        match mode {
            ChildStateMode::Visit | ChildStateMode::Stay => {
                self.send_app(&DataMessage::ChildStateSeen { id }, out);
                let changed = self
                    .watch
                    .child
                    .peer
                    .as_ref()
                    .is_none_or(|p| p.mode != mode || p.name != name);
                self.watch.child.peer = Some(PeerChild {
                    mode,
                    name: name.clone(),
                    last_at: now,
                });
                if changed {
                    emit(
                        out,
                        LinkEvent::OtherChildState {
                            mode,
                            name,
                            reason: None,
                        },
                    );
                }
            }
            ChildStateMode::Refresh => {
                if let Some(p) = self.watch.child.peer.as_mut() {
                    p.last_at = now;
                }
            }
            ChildStateMode::End | ChildStateMode::None => self.end_peer_child(reason, out),
        }
    }
}
