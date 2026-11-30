//! Predicates over `LinkEvent` for `World::count_events` and friends.

use guardedsleep_core::link::{LinkEvent, LinkState};

pub fn is_link_lost(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::LinkLost { .. })
}

pub fn is_restored(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::LinkRestored { .. })
}

pub fn is_peer_stopped(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::PeerStopped)
}

pub fn is_failed(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::Failed { .. })
}

/// An attempt failed for `reason`.
pub fn failed(reason: &str) -> impl Fn(&LinkEvent) -> bool + '_ {
    move |e| matches!(e, LinkEvent::Failed { reason: r } if r == reason)
}

pub fn is_security_warning(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::SecurityWarning { .. })
}

pub fn security_warning(key: &str) -> impl Fn(&LinkEvent) -> bool + '_ {
    move |e| matches!(e, LinkEvent::SecurityWarning { key: k } if k == key)
}

pub fn is_hint(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::Hint { .. })
}

pub fn hint(key: &str, active: bool) -> impl Fn(&LinkEvent) -> bool + '_ {
    move |e| matches!(e, LinkEvent::Hint { key: k, active: a } if k == key && *a == active)
}

/// The link status reached `Connected`.
pub fn is_connected(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::Status { status } if status.state == LinkState::Connected)
}
