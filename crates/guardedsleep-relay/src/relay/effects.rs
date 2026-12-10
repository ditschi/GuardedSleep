//! What the relay asks the platform to do, and why it closes a connection.

use std::fmt;

use guardedsleep_core::protocol::Role;

use super::ids::ConnId;

/// Why the relay closes a connection. `code` is the WebSocket close code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum CloseReason {
    HelloTimeout = 0,
    AdmissionTimeout,
    AdmissionRequired,
    AdmissionFailed,
    RateLimited,
    VersionMismatch,
    InvalidRoomId,
    BabyTaken,
    ParentCap,
    TooLarge,
    Stale,
    Capacity,
    /// A newer parent was admitted into the room (Required mode).
    Replaced,
    /// The pairing's admission key was removed (the pairing was forgotten).
    Revoked,
}

/// The close reason, its text and WebSocket close code on one row.
struct CloseRow {
    reason: CloseReason,
    code: u16,
    text: &'static str,
}

impl CloseRow {
    const fn new(reason: CloseReason, code: u16, text: &'static str) -> Self {
        Self { reason, code, text }
    }
}

const POLICY_VIOLATION: u16 = 1008;
const MESSAGE_TOO_BIG: u16 = 1009;
const GOING_AWAY: u16 = 1001;

const CLOSE_REASONS: usize = CloseReason::Revoked as usize + 1;

/// Row `n` belongs to the variant with discriminant `n`.
const CLOSE_TABLE: [CloseRow; CLOSE_REASONS] = [
    CloseRow::new(CloseReason::HelloTimeout, POLICY_VIOLATION, "hello timeout"),
    CloseRow::new(
        CloseReason::AdmissionTimeout,
        POLICY_VIOLATION,
        "admission timeout",
    ),
    CloseRow::new(
        CloseReason::AdmissionRequired,
        POLICY_VIOLATION,
        "admission required",
    ),
    CloseRow::new(
        CloseReason::AdmissionFailed,
        POLICY_VIOLATION,
        "admission failed",
    ),
    CloseRow::new(CloseReason::RateLimited, POLICY_VIOLATION, "rate limited"),
    CloseRow::new(
        CloseReason::VersionMismatch,
        POLICY_VIOLATION,
        "version mismatch",
    ),
    CloseRow::new(
        CloseReason::InvalidRoomId,
        POLICY_VIOLATION,
        "invalid room id",
    ),
    CloseRow::new(CloseReason::BabyTaken, POLICY_VIOLATION, "baby taken"),
    CloseRow::new(CloseReason::ParentCap, POLICY_VIOLATION, "parent cap"),
    CloseRow::new(CloseReason::TooLarge, MESSAGE_TOO_BIG, "message too large"),
    CloseRow::new(CloseReason::Stale, GOING_AWAY, "stale"),
    CloseRow::new(CloseReason::Capacity, POLICY_VIOLATION, "server full"),
    CloseRow::new(CloseReason::Replaced, GOING_AWAY, "replaced"),
    CloseRow::new(CloseReason::Revoked, GOING_AWAY, "revoked"),
];

// A missing, duplicated or misordered row fails the build, so the lookups below always hit.
const _: () = {
    let mut rest: &[CloseRow] = &CLOSE_TABLE;
    let mut i = 0;
    while let [row, tail @ ..] = rest {
        assert!(row.reason as usize == i);
        rest = tail;
        i += 1;
    }
};

impl CloseReason {
    fn row(self) -> Option<&'static CloseRow> {
        CLOSE_TABLE.get(self as usize)
    }

    pub fn code(self) -> u16 {
        self.row().map_or(POLICY_VIOLATION, |row| row.code)
    }

    pub fn text(self) -> &'static str {
        self.row().map_or("", |row| row.text)
    }
}

/// Operational events. They carry no addresses, ids, room ids or key material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogEvent {
    Connected,
    Admitted,
    Joined(Role),
    Left,
    Closed(CloseReason),
}

impl fmt::Display for LogEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogEvent::Connected => f.write_str("connected"),
            LogEvent::Admitted => f.write_str("admitted"),
            LogEvent::Joined(role) => write!(f, "joined as {}", role.as_str()),
            LogEvent::Left => f.write_str("left"),
            LogEvent::Closed(reason) => write!(f, "closed: {}", reason.text()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelayEffect {
    /// Send one WebSocket text frame.
    Send {
        conn: ConnId,
        text: String,
    },
    /// Send a WebSocket ping.
    Ping {
        conn: ConnId,
    },
    /// Close the socket (after flushing earlier `Send`s for it).
    Close {
        conn: ConnId,
        reason: CloseReason,
    },
    Log {
        event: LogEvent,
    },
    /// Give this member a fresh TURN credential: the platform signs it and sends
    /// `{"type":"ice_servers",...}` to `conn`. Emitted only into a complete room (one baby and one
    /// parent), before the `members` update that completes it, and again at half the credential
    /// lifetime while both roles stay joined. The relay holds no secret and no hash for this.
    IssueIceServers {
        conn: ConnId,
    },
}

pub(super) fn send(conn: ConnId, text: String) -> RelayEffect {
    RelayEffect::Send { conn, text }
}

pub(super) fn log(event: LogEvent) -> RelayEffect {
    RelayEffect::Log { event }
}

/// `Close` for the platform and the matching log line, in the order every close has emitted them.
pub(super) fn push_close(out: &mut Vec<RelayEffect>, conn: ConnId, reason: CloseReason) {
    out.push(RelayEffect::Close { conn, reason });
    out.push(log(LogEvent::Closed(reason)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_matches_its_reason_and_texts_are_distinct() {
        for row in &CLOSE_TABLE {
            assert_eq!(row.reason.code(), row.code);
            assert_eq!(row.reason.text(), row.text);
            assert!(!row.text.is_empty());
        }
        let mut texts: Vec<&str> = CLOSE_TABLE.iter().map(|row| row.text).collect();
        texts.sort_unstable();
        texts.dedup();
        assert_eq!(texts.len(), CLOSE_REASONS);
    }

    #[test]
    fn size_and_staleness_use_their_own_close_codes() {
        assert_eq!(CloseReason::TooLarge.code(), 1009);
        assert_eq!(CloseReason::Stale.code(), 1001);
        assert_eq!(CloseReason::Capacity.code(), 1008);
    }
}
