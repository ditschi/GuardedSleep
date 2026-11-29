//! The four rate limiters of a relay: join attempts and new rooms per client, frames per
//! connection before and after joining.

use super::config::RelayConfig;
use super::ids::{ClientKey, ConnId, Millis};
use crate::limiter::RateLimiter;

#[derive(Debug)]
pub(super) struct Limiters {
    hello: RateLimiter<ClientKey>,
    room: RateLimiter<ClientKey>,
    unjoined_frames: RateLimiter<ConnId>,
    joined_frames: RateLimiter<ConnId>,
}

impl Limiters {
    pub(super) fn new(cfg: &RelayConfig) -> Self {
        Self {
            hello: RateLimiter::new(cfg.hello_rate_per_min),
            room: RateLimiter::new(cfg.new_room_rate_per_min),
            // Entries are removed with their connection, so the map is bounded by `max_connections`.
            unjoined_frames: RateLimiter::new(cfg.frame_rate_unjoined_per_min)
                .with_max_keys(usize::MAX),
            joined_frames: RateLimiter::new(cfg.frame_rate_per_min).with_max_keys(usize::MAX),
        }
    }

    pub(super) fn take_hello(&mut self, client: ClientKey, now: Millis) -> bool {
        self.hello.take(client, now)
    }

    pub(super) fn take_room(&mut self, client: ClientKey, now: Millis) -> bool {
        self.room.take(client, now)
    }

    pub(super) fn take_frame(&mut self, conn: ConnId, joined: bool, now: Millis) -> bool {
        let limiter = if joined {
            &mut self.joined_frames
        } else {
            &mut self.unjoined_frames
        };
        limiter.take(conn, now)
    }

    /// Forgets the frame budgets of a connection that is gone.
    pub(super) fn forget(&mut self, conn: ConnId) {
        self.unjoined_frames.remove(&conn);
        self.joined_frames.remove(&conn);
    }

    /// Drops refilled client buckets; frame budgets leave with their connection instead.
    pub(super) fn prune(&mut self, now: Millis) {
        self.hello.prune(now);
        self.room.prune(now);
    }
}
