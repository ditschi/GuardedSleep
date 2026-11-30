//! The per-link rate limit of talk requests.

use super::TALK_RATE_MS;
use super::arbiter::TalkArbiter;
use crate::protocol::TalkDenyReason;

impl TalkArbiter {
    /// Rate limit per link: at most one request per [`TALK_RATE_MS`]. Every request counts, also a
    /// denied one, so a flood stays denied.
    pub fn rate(&mut self, now: u64) -> Result<(), TalkDenyReason> {
        let ok = self
            .last_request
            .is_none_or(|t| now.saturating_sub(t) >= TALK_RATE_MS);
        self.last_request = Some(now);
        if ok {
            Ok(())
        } else {
            Err(TalkDenyReason::Rate)
        }
    }
}
