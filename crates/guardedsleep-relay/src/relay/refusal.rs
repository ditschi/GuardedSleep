//! The error replies of the relay: a message the client can read, optionally with a close.

use serde_json::json;

use super::effects::{CloseReason, RelayEffect, send};
use super::ids::ConnId;

/// An `error` message to the client; the connection stays open.
#[derive(Debug, Clone, Copy)]
pub(super) struct ProtocolError {
    pub(super) code: &'static str,
    pub(super) message: &'static str,
}

impl ProtocolError {
    const fn new(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }

    /// The reply for `conn`.
    pub(super) fn reply(self, conn: ConnId) -> RelayEffect {
        let text = json!({ "type": "error", "code": self.code, "message": self.message });
        send(conn, text.to_string())
    }
}

/// An `error` message followed by closing the connection.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rejection {
    pub(super) error: ProtocolError,
    pub(super) reason: CloseReason,
}

impl Rejection {
    const fn new(error: ProtocolError, reason: CloseReason) -> Self {
        Self { error, reason }
    }
}

/// How the relay refuses a request.
#[derive(Debug, Clone, Copy)]
pub(super) enum Refusal {
    Reply(ProtocolError),
    Close(Rejection),
}

impl From<ProtocolError> for Refusal {
    fn from(error: ProtocolError) -> Self {
        Refusal::Reply(error)
    }
}

impl From<Rejection> for Refusal {
    fn from(rejection: Rejection) -> Self {
        Refusal::Close(rejection)
    }
}

pub(super) const BAD_JSON: ProtocolError = ProtocolError::new("BAD_JSON", "invalid message");
pub(super) const ALREADY_JOINED: ProtocolError =
    ProtocolError::new("INVALID_MESSAGE", "already joined");
pub(super) const UNEXPECTED_MESSAGE: ProtocolError =
    ProtocolError::new("INVALID_MESSAGE", "unexpected message");
pub(super) const NOT_JOINED: ProtocolError = ProtocolError::new("NOT_JOINED", "send hello first");
pub(super) const ROOM_MISMATCH: ProtocolError =
    ProtocolError::new("INVALID_MESSAGE", "room mismatch");
pub(super) const UNKNOWN_SIGNAL_TARGET: ProtocolError =
    ProtocolError::new("INVALID_MESSAGE", "unknown signal target");
pub(super) const SIGNAL_TARGET_REQUIRED: ProtocolError = ProtocolError::new(
    "SIGNAL_TARGET_REQUIRED",
    "set signal.to when more than two peers are in the room",
);

pub(super) const TOO_MANY_MESSAGES: Rejection = Rejection::new(
    ProtocolError::new("RATE_LIMITED", "too many messages"),
    CloseReason::RateLimited,
);
pub(super) const TOO_MANY_ATTEMPTS: Rejection = Rejection::new(
    ProtocolError::new("RATE_LIMITED", "too many attempts"),
    CloseReason::RateLimited,
);
pub(super) const TOO_MANY_ROOMS: Rejection = Rejection::new(
    ProtocolError::new("RATE_LIMITED", "too many rooms"),
    CloseReason::RateLimited,
);
pub(super) const ADMISSION_REQUIRED: Rejection = Rejection::new(
    ProtocolError::new("ADMISSION_REQUIRED", "admission required"),
    CloseReason::AdmissionRequired,
);
pub(super) const ADMISSION_FAILED: Rejection = Rejection::new(
    ProtocolError::new("ADMISSION_FAILED", "admission failed"),
    CloseReason::AdmissionFailed,
);
pub(super) const VERSION_MISMATCH: Rejection = Rejection::new(
    ProtocolError::new("UNSUPPORTED_PROTOCOL", "version mismatch"),
    CloseReason::VersionMismatch,
);
pub(super) const INVALID_ROOM_ID: Rejection = Rejection::new(
    ProtocolError::new("INVALID_MESSAGE", "invalid room id"),
    CloseReason::InvalidRoomId,
);
pub(super) const BABY_TAKEN: Rejection = Rejection::new(
    ProtocolError::new("BABY_TAKEN", "room already has a baby unit"),
    CloseReason::BabyTaken,
);
pub(super) const PARENT_CAP: Rejection = Rejection::new(
    ProtocolError::new("PARENT_CAP", "too many parent units"),
    CloseReason::ParentCap,
);
