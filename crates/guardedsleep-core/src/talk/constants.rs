//! The constants of talk-back: the limits and timeouts of one talk and the thresholds of the
//! playback check.

/// The baby unit ends a talk by itself this long after granting it, whatever the parent does.
pub const TALK_MAX_MS: u64 = 30_000;
/// At most one talk request per link per this long.
pub const TALK_RATE_MS: u64 = 1_000;
/// The parent gives up on a request that got neither a grant nor a denial after this long.
pub const TALK_ANSWER_TIMEOUT_MS: u64 = 3_000;
/// The baby starts the voice after this long even if the chime never reported its end.
pub const TALK_CHIME_TIMEOUT_MS: u64 = 1_500;
/// After `talk_end` the baby keeps playing this long, so the last words are not cut.
pub const TALK_DRAIN_MS: u64 = 300;
/// Noise detection stays paused this long after playback ended (the speaker's tail).
pub const TALK_NOISE_TAIL_MS: u64 = 2_000;
/// After every pause, new talks are denied until the gate ran unpaused for at least this long.
pub const TALK_COOLDOWN_MIN_MS: u64 = 10_000;
/// All talk pauses together stay within this budget ...
pub const TALK_BUDGET_MS: u64 = 90_000;
/// ... in any window of this length.
pub const TALK_BUDGET_WINDOW_MS: u64 = 600_000;
/// A grant is clamped to what is left of the budget after the chime and the tail; with less than
/// this left, the request is denied as `budget` instead.
pub const TALK_MIN_GRANT_MS: u64 = 5_000;
/// A parent that was not listening listens this long after releasing the talk button.
pub const TALK_AFTER_LISTEN_MS: u64 = 10_000;
/// The voice fades in over this long on the baby unit.
pub const TALK_FADE_IN_MS: u64 = 800;

/// The level rise (dB) over the room before the talk that counts as "heard". Tuned in the hardware
/// round (`add-talk-back` task 2.1 (f)).
pub const TALK_HEARD_MIN_DB: f64 = 6.0;
/// The room level before a talk is the median of the samples of this long before the chime.
pub const TALK_BASELINE_MS: u64 = 2_000;
/// Fewer samples than this before the chime (the gate had no 2 s of unpaused level yet): unknown.
pub const TALK_BASELINE_MIN_SAMPLES: usize = 8;
/// A baseline whose samples spread more than this (dB, highest to lowest) is unstable: unknown.
pub const TALK_BASELINE_UNSTABLE_DB: f64 = 10.0;
/// With the chime: the voice part of the check window is the first this long of playback.
pub const TALK_CHECK_VOICE_MS: u64 = 3_000;
/// Without the chime: the check window is the first this long of playback.
pub const TALK_CHECK_NO_CHIME_MS: u64 = 5_000;
/// A talk level (the incoming voice, `talk_level`) at or below this is silence: the parent said
/// nothing, so the voice part of the check does not judge.
pub const TALK_VOICE_FLOOR: f64 = 0.005;
/// Levels are compared in dB with this floor, so digital silence has a finite level.
pub const TALK_LEVEL_FLOOR: f64 = 0.0001;
/// This many unconfirmed talks in a row set `talk_audible: uncertain`.
pub const TALK_UNCONFIRMED_STREAK: u32 = 3;

/// Lowest talk-back volume step, in percent of the alarm stream maximum.
pub const TALK_LEVEL_MIN_PCT: u8 = 10;
/// Highest step. The 70 % top keeps the decision on infant hearing (`add-talk-back` S16).
pub const TALK_LEVEL_MAX_PCT: u8 = 70;
pub const TALK_LEVEL_STEP_PCT: u8 = 10;
pub const TALK_LEVEL_DEFAULT_PCT: u8 = 50;
