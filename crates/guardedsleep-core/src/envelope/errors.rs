//! Why sealing or opening failed.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealError {
    /// The message does not fit the class's bucket: a sender bug, never truncated.
    Oversized,
    /// The sequence counter of this session is used up (2^32 messages).
    SeqExhausted,
    /// `seal_to_peer` without a confirmed peer session.
    NoPeerSession,
    Crypto,
}

/// Why an envelope was dropped. None of them changes any state, and none may cause a reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenError {
    /// Shorter or longer than any envelope, an unknown class or role, or fields that do not fit
    /// the class.
    Malformed,
    UnsupportedVersion,
    /// Carries our own role: a reflected envelope.
    OwnRole,
    /// The AEAD tag did not verify: wrong key, a corrupted copy, or a changed header.
    BadTag,
    /// An envelope id already processed in this run.
    Duplicate,
    /// `recipient_session` is not our current session.
    WrongRecipient,
    /// A message other than `here` from a session that is not the peer's confirmed session.
    WrongSender,
    /// The sender's session was retired (it stopped, or a newer session replaced it).
    RetiredSender,
    /// The sequence number was already seen or is older than the window.
    ReplayedSeq,
    /// The baby unit pinned a parent and this envelope of a parent carries no valid parent tag:
    /// another device that holds the PSK (`pairing`, "One baby unit and one parent unit").
    NotPinned,
    /// A `here` echoes a challenge that is not open for its sender (unknown, wrong or used).
    BadChallenge,
    /// A `here` echoes a challenge that was valid once but is older than [`CHALLENGE_VALID_MS`].
    ChallengeExpired,
}

impl OpenError {
    /// Every error with its stable name (reports and the sim traces use the names).
    pub(super) const NAMES: [(OpenError, &'static str); 12] = [
        (OpenError::Malformed, "malformed"),
        (OpenError::UnsupportedVersion, "unsupported_version"),
        (OpenError::OwnRole, "own_role"),
        (OpenError::BadTag, "bad_tag"),
        (OpenError::Duplicate, "duplicate"),
        (OpenError::WrongRecipient, "wrong_recipient"),
        (OpenError::WrongSender, "wrong_sender"),
        (OpenError::RetiredSender, "retired_sender"),
        (OpenError::ReplayedSeq, "replayed_seq"),
        (OpenError::NotPinned, "not_pinned"),
        (OpenError::BadChallenge, "bad_challenge"),
        (OpenError::ChallengeExpired, "challenge_expired"),
    ];

    pub fn as_str(self) -> &'static str {
        Self::NAMES
            .iter()
            .find(|(error, _)| *error == self)
            .map_or("unknown", |(_, name)| name)
    }
}

// A new variant goes last in the enum and gets its row in `NAMES`; this fails to compile otherwise.
const _: () = assert!(OpenError::ChallengeExpired as usize + 1 == OpenError::NAMES.len());
