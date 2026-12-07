//! The wall clock and what it is for: the `here` message and the `clock_skew` hint. The wall
//! clock never drives liveness or escalation, which run on the monotonic clock.

use serde_json::Value;

use super::LinkAction;
use super::constants::CLOCK_SKEW_S;
use super::message_keys::HINT_CLOCK_SKEW;
use super::state::Link;

impl Link {
    /// The core clock of the last input.
    pub(crate) fn now_ms(&self) -> u64 {
        self.now
    }

    /// The platform's wall clock (Unix seconds), noted with the monotonic time it arrived at.
    pub(super) fn set_wall_clock(&mut self, unix_s: u64) {
        self.wall.unix_s = Some(unix_s);
        self.wall.at = self.now;
    }

    /// Last wall clock the platform reported (Unix seconds).
    pub fn wall_clock_unix_s(&self) -> Option<u64> {
        self.wall.unix_s
    }

    /// Our wall clock now (Unix seconds): the last report plus the monotonic time since.
    pub(super) fn wall_now(&self) -> Option<u64> {
        self.wall
            .unix_s
            .map(|w| w.saturating_add(self.now.saturating_sub(self.wall.at) / 1000))
    }

    /// Our wall clock is known and still before `until_s` (Unix seconds).
    pub(super) fn wall_before(&self, until_s: u64) -> bool {
        self.wall_now().is_some_and(|w| w < until_s)
    }

    /// A `here` of the peer's confirmed session carries its wall clock: more than 10 minutes apart
    /// raises the `clock_skew` hint on both devices, closer clears it.
    pub(super) fn check_clock(&mut self, message: &[u8], out: &mut Vec<LinkAction>) {
        let Some(own) = self.wall_now() else {
            return;
        };
        let Some(theirs) = serde_json::from_slice::<Value>(message)
            .ok()
            .and_then(|v| v.get("t").and_then(Value::as_u64))
        else {
            return;
        };
        self.wall.peer_skew = own.abs_diff(theirs) > CLOCK_SKEW_S;
        self.refresh_clock_hint(out);
    }

    /// `clock_skew` is up while the peer's clock differs from ours by more than [`CLOCK_SKEW_S`].
    pub(super) fn refresh_clock_hint(&mut self, out: &mut Vec<LinkAction>) {
        self.set_hint(HINT_CLOCK_SKEW, self.wall.peer_skew, out);
    }
}
