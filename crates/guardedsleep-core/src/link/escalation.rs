//! The status of the link and the escalation levels of an outage (ADR-017 §5): level 1 after
//! 20 s without a sign of life, level 2 (the alarm) after `alarm_after_ms`, level 3 after 3 min.

use super::LinkAction;
use super::constants::{LEVEL1_MS, LEVEL3_MS, MEDIA_BLOCKED_AFTER, UNREACHABLE_AFTER_MS};
use super::event::{LinkEvent, emit};
use super::state::{Link, Mode};
use super::status::{AlertMode, LinkState, LinkStatus};
use crate::mailbox::{ListenerRole, MailboxKind};
use crate::protocol::Role;

/// The cause key of a baby with no place left (`places_full`).
const PLACES_FULL_CAUSE: &str = "places_full";
/// The cause key of a parent device the baby device removed (`parent-manager-role`).
const REMOVED_CAUSE: &str = "removed";
/// The cause key of a baby device that did not answer for a day (calm, never an alarm).
const UNREACHABLE_CAUSE: &str = "baby_unreachable";

impl Link {
    /// Whether the baby device let this parent pairing manage it (`LinkConfig::manager`).
    pub fn is_manager(&self) -> bool {
        self.cfg.manager
    }

    /// The baby device's switch for this pairing; the only way the flag changes on a running link.
    pub(crate) fn set_manager(&mut self, manager: bool) {
        self.cfg.manager = manager;
    }

    pub fn status(&self) -> Option<&LinkStatus> {
        self.outage.last_status.as_ref()
    }

    /// When the contact was last alive, or the start of the run before any contact.
    fn down_since(&self) -> u64 {
        self.outage.last_alive.unwrap_or(self.started_at)
    }

    pub(super) fn natural_level(&self) -> u8 {
        let down = self.now.saturating_sub(self.down_since());
        // Not connected yet: orange at most, the chain does the rest (`chain.rs`).
        if !self.connected_once() {
            return u8::from(down >= LEVEL1_MS);
        }
        if down >= LEVEL3_MS {
            3
        } else if down >= self.cfg.alarm_after_ms {
            2
        } else if down >= LEVEL1_MS {
            1
        } else {
            0
        }
    }

    /// Level while the link is down and running; 0 otherwise.
    pub(super) fn current_level(&self) -> u8 {
        if self.mode != Mode::Running {
            return 0;
        }
        if self.outage.peer_stopped || self.live_verified() {
            return 0;
        }
        self.natural_level()
    }

    /// Every mailbox of the pairing is a LAN address. The listener the baby appended is none of
    /// the pairing's.
    fn only_lan_pairing(&self) -> bool {
        let mut pairing = self
            .mb
            .relays
            .iter()
            .filter(|m| {
                m.listener == ListenerRole::None
                    || self.cfg.mailboxes.iter().any(|c| c.url == m.url)
            })
            .peekable();
        pairing.peek().is_some() && pairing.all(|m| m.kind == MailboxKind::Lan)
    }

    /// The troubleshooter hint of level 2, most likely cause first.
    fn cause(&self) -> Option<String> {
        let cause = if !self.mb.servers().any(|m| m.is_joined()) {
            // Only when the pairing has no internet relay at all is the user on a purely local
            // path, so the advice differs (changed address, client isolation) from "check the
            // internet". Mixed pairings are the norm and keep the internet advice.
            if self.only_lan_pairing() {
                "lan_unreachable"
            } else {
                "server_unreachable"
            }
        } else if !self.peer_ready() {
            "peer_absent"
        } else if self.outage.media_failures >= MEDIA_BLOCKED_AFTER {
            "media_blocked"
        } else {
            return None;
        };
        Some(cause.to_owned())
    }

    /// The sticky cause that outlives the state, most urgent first.
    fn sticky_cause(&self) -> Option<String> {
        [
            (self.outage.update_required, "update_required"),
            (self.trust.pair_again, "pair_again"),
            (self.trust.baby_unrecognised, "baby_unrecognised"),
            (self.trust.places_full_seen, PLACES_FULL_CAUSE),
        ]
        .into_iter()
        .find_map(|(on, key)| on.then(|| key.to_owned()))
    }

    /// Recomputes the status and emits it (and `PeerStopped` on the transition into that state)
    /// when it changed.
    pub(super) fn refresh_status(&mut self, out: &mut Vec<LinkAction>) {
        let Some(status) = self.current_status(out) else {
            return;
        };
        if self.outage.last_status.as_ref() == Some(&status) {
            return;
        }
        let entered_stopped = self.enters_peer_stopped(&status);
        self.outage.last_status = Some(status.clone());
        if entered_stopped {
            emit(out, LinkEvent::PeerStopped);
        }
        emit(out, LinkEvent::Status { status });
    }

    fn enters_peer_stopped(&self, status: &LinkStatus) -> bool {
        if status.state != LinkState::PeerStopped {
            return false;
        }
        self.status()
            .is_none_or(|last| last.state != LinkState::PeerStopped)
    }

    /// The status for the current mode; `None` before the first start.
    fn current_status(&mut self, out: &mut Vec<LinkAction>) -> Option<LinkStatus> {
        let hint = self.sticky_cause();
        Some(match self.mode.clone() {
            Mode::Idle if !self.has_started => return None,
            Mode::Idle => LinkStatus::plain(LinkState::Stopped, None, None),
            Mode::Failed(key) => LinkStatus::plain(LinkState::FailedNeedsUser, Some(key), None),
            Mode::Removed => {
                LinkStatus::plain(LinkState::Stopped, None, Some(REMOVED_CAUSE.to_owned()))
            }
            Mode::PlacesFull => {
                LinkStatus::plain(LinkState::Stopped, None, Some(PLACES_FULL_CAUSE.to_owned()))
            }
            Mode::Running => {
                let status = self.running_status(hint, out);
                // Levels 2 and 3 on the device that holds a child state are screen and vibration only.
                let screen_only = status.level >= 2 && self.holds_child_state();
                LinkStatus {
                    alert_mode: if screen_only {
                        AlertMode::ScreenVibration
                    } else {
                        AlertMode::Tone
                    },
                    ask_loud_child: self.loud_child_asked(),
                    ..status
                }
            }
        })
    }

    fn running_status(&mut self, hint: Option<String>, out: &mut Vec<LinkAction>) -> LinkStatus {
        if self.outage.peer_stopped {
            return LinkStatus {
                last_alive_ms: self.outage.last_alive,
                ..LinkStatus::plain(LinkState::PeerStopped, None, hint)
            };
        }
        if self.live_verified() {
            return LinkStatus::plain(LinkState::Connected, None, hint);
        }
        self.outage_status(hint, out)
    }

    /// Connecting or reconnecting: the level, the times of the outage and, from level 2 on, the
    /// `LinkLost` event (once per outage).
    fn outage_status(&mut self, hint: Option<String>, out: &mut Vec<LinkAction>) -> LinkStatus {
        let now = self.now;
        if self.outage.ack_until.is_some_and(|until| now >= until) {
            self.outage.ack_until = None;
        }
        let natural = self.natural_level();
        self.outage.max_level = self.outage.max_level.max(natural);
        let down_since = self.down_since();
        if natural >= 2 && !self.outage.lost_emitted {
            self.outage.lost_emitted = true;
            let down_ms = now.saturating_sub(down_since);
            emit(out, LinkEvent::LinkLost { down_ms });
        }
        let acknowledged = self.outage.ack_until.is_some();
        let level = if acknowledged {
            natural.min(2)
        } else {
            natural
        };
        // The quiet chain never reaches level 2, yet the orange state opens the troubleshooter from
        // level 1 (`quiet-until-first-connection` design §2), so its cause is due from there.
        // The calm hint of a parent that reached no baby device for a day (`parent-manager-role`
        // D4): it never changes the level, raises no alarm and keeps the pairing, so it cannot
        // claim a removal it cannot prove. The timer is this core's, from this run's last life.
        let unreachable =
            self.cfg.role == Role::Parent && now.saturating_sub(down_since) >= UNREACHABLE_AFTER_MS;
        let cause_from = if self.chain_running() { 1 } else { 2 };
        // The day-long hint yields to every concrete cause: only no cause or `peer_absent` (the
        // very thing the hint explains) is replaced, so a blocked network or media stays visible.
        let shown = self.cause().filter(|_| level >= cause_from);
        let replaced = unreachable && matches!(shown.as_deref(), None | Some("peer_absent"));
        let shown = replaced.then(|| UNREACHABLE_CAUSE.to_owned()).or(shown);
        LinkStatus {
            state: self.outage_state(),
            level,
            key: None,
            cause: hint.or(shown),
            acknowledged_until: self.outage.ack_until,
            last_alive_ms: self.outage.last_alive,
            down_since_ms: Some(down_since),
            next_level_at_ms: if acknowledged {
                None
            } else {
                self.with_chain_slot(self.next_level_at(natural, down_since))
            },
            alert_mode: AlertMode::Tone,
            ask_loud_child: false,
        }
    }

    fn outage_state(&self) -> LinkState {
        if self.outage.verified_in_run {
            LinkState::Reconnecting
        } else {
            LinkState::Connecting
        }
    }

    /// When the level after `natural` starts, counted from `down_since`; `None` at level 3.
    fn next_level_at(&self, natural: u8, down_since: u64) -> Option<u64> {
        let after = match natural {
            0 => LEVEL1_MS,
            // Not connected yet: level 1 is the ceiling, the chain has the next wake-up.
            1 if !self.connected_once() => return None,
            1 => self.cfg.alarm_after_ms,
            2 => LEVEL3_MS,
            _ => return None,
        };
        Some(down_since.saturating_add(after))
    }
}
