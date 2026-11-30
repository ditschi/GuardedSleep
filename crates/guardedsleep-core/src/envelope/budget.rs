//! How often a device may answer: the limits that keep a flood of `here` from making it chatty.

use std::collections::VecDeque;

use super::{
    CHALLENGE_MIN_INTERVAL_MS, ECHO_MIN_INTERVAL_MS, REPLY_BUDGET, REPLY_BUDGET_WINDOW_MS,
};
use crate::time::MonoMs;

/// Reply limits: a new challenge at most once per 5 s, a repeated echo at most once per 5 s and
/// at most 10 replies per 10 minutes while a confirmed session exists.
pub(super) struct ReplyBudget {
    last_challenge: Option<MonoMs>,
    last_echo: Option<MonoMs>,
    replies: VecDeque<MonoMs>,
}

impl ReplyBudget {
    pub(super) fn new() -> Self {
        Self {
            last_challenge: None,
            last_echo: None,
            replies: VecDeque::new(),
        }
    }

    /// Whether one more reply fits; `issuing` is a reply with a new challenge and `has_peer` tells
    /// whether a confirmed session exists (the 10-minute budget applies only then).
    pub(super) fn allows(&self, now: MonoMs, issuing: bool, has_peer: bool) -> bool {
        if issuing && self.challenge_too_recent(now) {
            return false;
        }
        !(has_peer && self.recent_replies(now) >= REPLY_BUDGET)
    }

    fn challenge_too_recent(&self, now: MonoMs) -> bool {
        self.last_challenge
            .is_some_and(|t| now.since(t).as_millis() < CHALLENGE_MIN_INTERVAL_MS)
    }

    fn recent_replies(&self, now: MonoMs) -> usize {
        self.replies
            .iter()
            .filter(|t| now.since(**t).as_millis() < REPLY_BUDGET_WINDOW_MS)
            .count()
    }

    /// Whether the last repeated echo is long enough ago.
    pub(super) fn echo_is_due(&self, now: MonoMs) -> bool {
        self.last_echo
            .is_none_or(|t| now.since(t).as_millis() >= ECHO_MIN_INTERVAL_MS)
    }

    pub(super) fn spend(&mut self, now: MonoMs, issuing: bool) {
        if issuing {
            self.last_challenge = Some(now);
        }
        self.replies.push_back(now);
        while self
            .replies
            .front()
            .is_some_and(|t| now.since(*t).as_millis() >= REPLY_BUDGET_WINDOW_MS)
        {
            self.replies.pop_front();
        }
    }

    /// Spends one reply on a repeated echo.
    pub(super) fn spend_echo(&mut self, now: MonoMs) {
        self.spend(now, false);
        self.last_echo = Some(now);
    }
}
