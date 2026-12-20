//! Talk-back end to end between two `Link`s (`add-talk-back` specs `talk-back`, `audio-monitoring`,
//! `link-supervision`, `parent-alerts`): grant and every denial, the trust gate, the noise pause,
//! the budget, the playback check, and teardown on every path that drops the live
//! attempt.

#[path = "../common/mod.rs"]
mod common;

mod after_listen;
mod budget;
mod denials;
mod grant;
mod listen;
mod noise_pause;
mod playback_check;
mod stale_level;
mod support;
mod talk_end;
mod teardown;
mod timers;
mod wire;
