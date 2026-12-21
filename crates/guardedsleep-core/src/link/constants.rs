//! Timings and limits of the link supervision (ADR-017), in milliseconds unless the name says
//! otherwise.

/// Retry delays before the next attempt, indexed by consecutive failures (ADR-017 §6).
pub(super) const BACKOFF_MS: [u64; 5] = [0, 1_000, 2_000, 4_000, 8_000];
pub(super) const CAP_MS: u64 = 15_000;
pub(super) const LONG_OUTAGE_MS: u64 = 600_000;
pub(super) const LONG_CAP_MS: u64 = 30_000;
pub(super) const MISMATCH_HOLD_MS: u64 = 15_000;
/// How long the baby keeps an attempt open after it sent `places_full`, so a real DataChannel
/// delivers the message before the close (`baby-hub-five-parents`, design section 2).
pub const REFUSE_LINGER_MS: u64 = 2_000;
pub(super) const SIGNALING_PING_MS: u64 = 15_000;
pub(super) const SIGNALING_DEAD_MS: u64 = 35_000;
pub(super) const SIGNALING_OPEN_TIMEOUT_MS: u64 = 15_000;
pub(super) const LEVEL1_MS: u64 = 20_000;
pub(super) const LEVEL3_MS: u64 = 180_000;
/// A parent that reached no baby device for this long shows the calm "can't reach" hint.
pub(super) const UNREACHABLE_AFTER_MS: u64 = 86_400_000;
pub(super) const ACK_MS: u64 = 300_000;
/// The one Listen: it runs this long from its start, from every "+1 min" and from a talk
/// release (`one-quiet-rule` D3). The core owns the timer; no platform counts it.
pub const LISTEN_MS: u64 = 60_000;
/// A parent noise event ends after this long without a loud signal (the 2-minute quiet rule).
pub(super) const NOISE_EVENT_QUIET_MS: u64 = 120_000;
pub(super) const QUIET_RATE_MS: u64 = 10_000;
/// The baby applies at most one parent gate request per link in this time, from the last applied
/// one and across attempts. 250 ms below the parent's own limit, so jitter cannot drop a legal
/// request (`parent-adjusts-sensitivity` D5).
pub(super) const GATE_REQUEST_RATE_MS: u64 = 750;
/// The parent core sends at most one gate request in this time and refuses an earlier one.
pub(super) const GATE_REQUEST_PARENT_RATE_MS: u64 = 1_000;
/// The parent shows a gate request as failed this long after sending it (`parent-adjusts-sensitivity` D6).
pub(super) const GATE_REQUEST_WINDOW_MS: u64 = 11_000;
/// "Undo" of a gate change is offered this long after the change was applied
/// (`parent-adjusts-sensitivity` D10, owner 2026-12-13).
pub(super) const GATE_UNDO_WINDOW_MS: u64 = 600_000;
/// How long a parent waits for the baby to apply a quiet request before it shows a failure: the
/// baby's rate limit plus 1 s, so a second tap after a failure lands after the baby's `>=` check.
/// One copy for Kotlin and TypeScript (`audio-monitoring`, "Request while the link is down").
pub const SILENCE_REQUEST_WINDOW_MS: u64 = QUIET_RATE_MS + 1_000;
/// The holder of the child state refreshes it this often (`one-quiet-rule` D5).
pub const CHILD_STATE_REFRESH_MS: u64 = 20_000;
/// The hub ends a state whose holder's link is up and silent this long (`lost`), and the other
/// parent's core ends the state the hub stopped refreshing after the same time.
pub const CHILD_STATE_STALE_MS: u64 = 90_000;
/// The hub ends a state whose holder's link has been down this long (`lost`).
pub const CHILD_STATE_LOST_MS: u64 = 60_000;
/// The longest a visit lasts without a confirmation, however it is refreshed (`unconfirmed`).
pub const CHILD_STATE_VISIT_CEILING_MS: u64 = 32 * 60_000;
/// The longest a stay lasts without a confirmation, however it is refreshed (`unconfirmed`).
pub const CHILD_STATE_STAY_CEILING_MS: u64 = (8 * 60 + 2) * 60_000;
/// How long the hub waits for the other parent's `child_state_seen` before it calls the state not
/// delivered.
pub const CHILD_STATE_SEEN_MS: u64 = 5_000;
/// The baby's link takes at most one `child_state` per this long from one parent.
pub const CHILD_STATE_RATE_MS: u64 = 1_000;
/// The probe tone of a test alert (`multi-parent-pairings`, design 4.1): frequency, length and RMS
/// the platforms render with the values of `LinkAction::ProbeTone`, and the quiet time after it
/// before another link may send audio again. One copy for Kotlin and TypeScript.
pub const PROBE_TONE_HZ: u32 = 1000;
pub const PROBE_TONE_MS: u64 = 3_000;
pub const PROBE_TONE_RMS: f64 = 0.25;
pub const PROBE_TAIL_MS: u64 = 300;
pub(super) const MIC_SILENT_MS: u64 = 30_000;
/// Every delay and volume step interval of a test alert shrinks to this, a delay of 0 stays 0
/// (`rework-noise-alerting`, requirement "Test alert").
pub(super) const TEST_COMPRESS_MS: u64 = 3_000;
/// A level older than this is not sent (`audio-monitoring`, "a stale level is never sent").
pub(super) const LEVEL_STALE_MS: u64 = 3_000;
pub(super) const MEDIA_BLOCKED_AFTER: u32 = 3;
pub(super) const FIRST_PAIRING_MISMATCHES: u32 = 2;
pub(crate) const ALERT_LOG_CAP: usize = 128;
/// How many closed attempts each side remembers (`link-supervision`, "Answers name their offer"):
/// signaling that names one of them is dropped, so a late frame of a failed attempt cannot
/// replace or bind to the live one. Oldest first out; the list only drops frames, it never
/// admits one.
pub(super) const CLOSED_ATTEMPTS_REMEMBERED: usize = 8;
/// The presence message (`here`): its content is only a tag; role, session and challenge travel in
/// the authenticated envelope fields.
pub(super) const HERE_MESSAGE: &str = r#"{"type":"here"}"#;
/// Unsolicited `here` repeats while the peer is a room member but has not confirmed a session:
/// after these delays, then every [`HERE_LONG_MS`].
pub(super) const HERE_BACKOFF_MS: [u64; 3] = [5_000, 15_000, 60_000];
pub(super) const HERE_LONG_MS: u64 = 300_000;

/// The longest relay frame the core parses (`signaling-mailboxes`: 64 KiB, the platforms' cap too).
/// A longer frame is dropped before it is parsed and does not count as the relay being alive.
pub(super) const MAX_SIGNALING_FRAME_BYTES: usize = 64 * 1024;

/// The most `members` entries one frame may contribute. A room holds 1 baby and at most 5 parents
/// plus ourselves, so 16 leaves headroom for growth while a hostile relay cannot make the core
/// seal one `here` per fake peer. Entries beyond it are dropped, the link goes on.
pub(super) const MAX_MEMBERS: usize = 16;
/// While an attempt is verified the mailboxes are closed; every 30 minutes they open briefly to
/// check that a recovery path still exists (`signaling-mailboxes`, "Mailboxes closed while
/// connected").
pub(super) const PROBE_EVERY_MS: u64 = 30 * 60 * 1000;
/// A reachability probe that has not connected after this long counts as unreachable.
pub(super) const PROBE_TIMEOUT_MS: u64 = 10_000;
/// A pinned baby waits this long after the DTLS verification for the parent proof.
pub(super) const PARENT_PROOF_WAIT_MS: u64 = 10_000;
/// At most one `unknown_parent_attempt` warning per this long.
pub(super) const PARENT_WARN_MIN_MS: u64 = 300_000;
/// After this many attempts in a row in which the pinned baby gave no proof the parent says the
/// baby does not recognise it.
pub(super) const BABY_UNRECOGNISED_AFTER: u32 = 3;
/// The peers' wall clocks may differ this much (seconds) before the `clock_skew` hint appears.
pub(super) const CLOCK_SKEW_S: u64 = 600;
/// An offer, answer or `request_offer` that got no reply after this long is sent once more, with
/// the same envelope id (`signaling-mailboxes`, "Delivery is acknowledged by the peer").
pub(super) const RESEND_AFTER_MS: u64 = 6_000;
/// A baby that sees a ready parent waits this long for the parent's `request_offer` before it
/// offers unasked (`Offer direction`). Without it the baby's presence-triggered offer and the
/// parent's request cross and the setup builds two attempts. Longer than a mailbox round trip,
/// shorter than [`RESEND_AFTER_MS`], so a lost request costs one grace, not a resend.
pub(super) const BABY_OFFER_GRACE_MS: u64 = 2_500;
/// Local ICE candidates are bundled into one `ice` message: the first batch leaves this long after
/// the first candidate, a second batch no sooner than [`ICE_SECOND_BATCH_MS`] after the first.
pub(super) const ICE_FLUSH_MS: u64 = 400;
pub(super) const ICE_SECOND_BATCH_MS: u64 = 2_000;
/// The PSK is 32 random bytes (QR pairing, ADR-004).
pub(super) const PSK_LEN: usize = 32;
/// Longest gap between `audio_level` samples that still counts as "the baby was listening".
pub(crate) const MAX_AUDIO_GAP_MS: u64 = 2_000;
/// The audio tail: the microphone path stays open this long after the last loud sample of a
/// noise event that passed the hold (`noise-hold-and-audio-tail`). The gate's own release time
/// is the floor, so a short tail never closes the path before the gate itself turns quiet.
pub const MIN_AUDIO_TAIL_MS: u64 = 2_000;
pub const MAX_AUDIO_TAIL_MS: u64 = 60_000;
pub const DEFAULT_AUDIO_TAIL_MS: u64 = 15_000;
/// A tail never keeps the path open longer than this after the gate turned quiet.
pub(super) const AUDIO_TAIL_CAP_MS: u64 = 180_000;
pub(super) const LOW_BATTERY_PCT: u8 = 15;
pub(super) const CRITICAL_BATTERY_PCT: u8 = 5;
pub const MIN_HEARTBEAT_MS: u64 = 5_000;
pub const MAX_HEARTBEAT_MS: u64 = 10_000;

/// The warning tone before the live audio and at every volume step.
pub const ALERT_TONE_MS: u64 = 2_000;
pub(super) const VOLUME_STEPS: u8 = 5;
pub(super) const VOLUME_STEP_MS: u64 = 20_000;

/// Notification re-alerts for the wrist and paired devices: one at the alert start and one every
/// 20 s, at most 5 per event (`add-watch-and-assistive-alerts` D0).
pub(super) const NOTIFICATION_REALERT_MS: u64 = 20_000;
pub(super) const NOTIFICATION_REALERTS: u8 = 5;
/// Full volume comes at the latest this long after the sound channel starts.
pub(super) const FULL_VOLUME_BOUND_MS: u64 = 90_000;
/// A channel starts only while the last loud report is at most this old: the 3 s "noise recent"
/// window plus 10 s, one longest heartbeat interval (the core sees the level only through the
/// baby's heartbeats while the noise lasts).
pub(super) const STILL_LOUD_MS: u64 = 13_000;
// A continuously loud baby reports once per heartbeat. If the longest interval plus the 3 s window
// exceeded the loud window, loud time would never add up (no pause breakthrough, no sound rule).
const _: () = assert!(MAX_HEARTBEAT_MS + 3_000 <= STILL_LOUD_MS);
// The last step starts within the bound (tone included).
const _: () =
    assert!(ALERT_TONE_MS + (VOLUME_STEPS as u64 - 1) * VOLUME_STEP_MS <= FULL_VOLUME_BOUND_MS);

/// A test alert ends this long after its last step at the latest: the longest delay, the steps
/// after the first one, and one more interval of audio at full volume.
pub(super) const TEST_BOUND_MS: u64 = 30_000;
const _: () = assert!((VOLUME_STEPS as u64 + 1) * TEST_COMPRESS_MS <= TEST_BOUND_MS);

/// The delays a custom channel offers besides Off: Now, after 30 s, after 1 minute.
pub const ALERT_DELAYS_MS: [u64; 3] = [0, 30_000, 60_000];

/// The Quiet a tap starts: 10 minutes.
pub const PAUSE_DEFAULT_MS: u64 = 600_000;
/// What one "+10 min" adds to the end of Quiet.
pub const PAUSE_EXTEND_MS: u64 = 600_000;
/// The longest Quiet: start, "+10 min" and restore end it no later than this after the input.
pub(super) const PAUSE_MAX_MS: u64 = 1_800_000;
// The start needs no clamp: the default never exceeds the cap.
const _: () = assert!(PAUSE_DEFAULT_MS <= PAUSE_MAX_MS);

/// A pause breaks through (ends, soft alert follows) when this much loud time accumulated within
/// the span (`rework-noise-alerting`, design D5).
pub(super) const BREAKTHROUGH_LOUD_MS: u64 = 60_000;
pub(super) const BREAKTHROUGH_SPAN_MS: u64 = 120_000;

/// After Quiet ended at its time, a new alert is soft for this window (fixed 10 minutes);
/// its tone and audio start when `SOFT_LOUD_MS` of loud time accumulated within
/// `SOFT_LOUD_SPAN_MS` (`rework-noise-alerting`, "Soft alert window").
pub const SOFT_LOUD_MS: u64 = 20_000;
pub const SOFT_LOUD_SPAN_MS: u64 = 60_000;
pub const SOFT_WINDOW_MS: u64 = 600_000;

/// A peer id answered with `here` is not answered again within this window, so a relay that flaps
/// ids cannot turn every frame into seals.
pub(super) const ANNOUNCE_DEDUP_MS: u64 = 5_000;
