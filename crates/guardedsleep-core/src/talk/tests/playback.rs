//! The playback check: when a talk counts as heard.

use super::{at, ms};
use crate::protocol::PlaybackResult;
use crate::talk::levels::{db, median};
use crate::talk::{CheckStart, PlaybackCheck};
use crate::time::{DurationMs, MonoMs};

/// A room whose samples all have one root-mean-square level, on the scale of the noise threshold.
#[derive(Clone, Copy)]
struct Room {
    rms: f64,
}

impl Room {
    fn of(rms: f64) -> Self {
        Self { rms }
    }

    /// Ten samples in the 2 s before 10 000 ms.
    fn samples(self) -> Vec<(u64, f64)> {
        (0..=10).map(|i| (8_000 + i * 200, self.rms)).collect()
    }
}

fn start_of(room: &[(u64, f64)]) -> CheckStart<'_> {
    CheckStart {
        recent: room,
        threshold: 0.12,
        noise_event: false,
        raw: true,
        chime: true,
    }
}

fn check(room: &[(u64, f64)], chime: bool) -> PlaybackCheck {
    PlaybackCheck::start(
        10_000,
        CheckStart {
            chime,
            ..start_of(room)
        },
    )
}

/// A run of equal level samples in 100 ms steps, with the level of the incoming voice if any.
struct Burst {
    from: MonoMs,
    length: DurationMs,
    room: Room,
    voice: Option<f64>,
}

impl Burst {
    /// Only the room, no voice.
    fn room(from: MonoMs, length: DurationMs, room: Room) -> Self {
        Self {
            from,
            length,
            room,
            voice: None,
        }
    }

    /// The room with a loud incoming voice.
    fn voiced(from: MonoMs, length: DurationMs, room: Room) -> Self {
        Self {
            voice: Some(0.3),
            ..Self::room(from, length, room)
        }
    }

    fn feed(&self, c: &mut PlaybackCheck) {
        for i in 0..=self.length.as_millis() / 100 {
            c.sample(self.from.as_millis() + i * 100, self.room.rms, self.voice);
        }
    }
}

/// A check over a quiet room (0.01) that heard `chime` during the chime and `voice` while
/// the voice played.
fn after_chime_and_voice(chime: Room, voice: Room) -> PlaybackCheck {
    let mut c = check(&Room::of(0.01).samples(), true);
    Burst::room(at(10_000), ms(600), chime).feed(&mut c);
    c.voice_started(10_600);
    Burst::voiced(at(10_600), ms(3_000), voice).feed(&mut c);
    c
}

#[test]
fn a_louder_room_during_the_chime_is_heard() {
    let mut c = after_chime_and_voice(Room::of(0.05), Room::of(0.01));
    assert_eq!(c.poll(13_600), Some(PlaybackResult::Heard));
    assert_eq!(c.finish(), PlaybackResult::Heard);
}

#[test]
fn the_voice_alone_can_make_a_talk_heard() {
    let mut c = after_chime_and_voice(Room::of(0.01), Room::of(0.04));
    assert_eq!(c.poll(13_600), Some(PlaybackResult::Heard));
}

#[test]
fn a_room_that_stays_as_quiet_is_unconfirmed() {
    let mut c = after_chime_and_voice(Room::of(0.011), Room::of(0.012));
    assert_eq!(c.poll(13_500), None, "the window is still open");
    assert_eq!(c.poll(13_600), Some(PlaybackResult::Unconfirmed));
}

#[test]
fn without_a_chime_a_silent_parent_is_not_judged() {
    let mut c = check(&Room::of(0.01).samples(), false);
    c.voice_started(10_000);
    Burst {
        voice: Some(0.001),
        ..Burst::room(at(10_000), ms(5_000), Room::of(0.011))
    }
    .feed(&mut c);
    assert_eq!(c.poll(14_999), None);
    assert_eq!(c.poll(15_000), Some(PlaybackResult::Unknown));
}

#[test]
fn without_a_chime_the_voice_samples_decide() {
    let mut quiet = check(&Room::of(0.01).samples(), false);
    quiet.voice_started(10_000);
    Burst::voiced(at(10_000), ms(5_000), Room::of(0.011)).feed(&mut quiet);
    assert_eq!(quiet.poll(15_000), Some(PlaybackResult::Unconfirmed));
    let mut loud = check(&Room::of(0.01).samples(), false);
    loud.voice_started(10_000);
    Burst::voiced(at(10_000), ms(5_000), Room::of(0.05)).feed(&mut loud);
    assert_eq!(loud.poll(15_000), Some(PlaybackResult::Heard));
}

/// A loud chime and a loud voice, then the verdict.
fn loud_after(c: &mut PlaybackCheck) -> PlaybackResult {
    Burst::room(at(10_000), ms(600), Room::of(0.5)).feed(c);
    c.voice_started(10_600);
    Burst::voiced(at(10_600), ms(3_000), Room::of(0.5)).feed(c);
    c.finish()
}

#[test]
fn the_check_cannot_decide_without_raw_capture() {
    let quiet = Room::of(0.01).samples();
    let mut c = PlaybackCheck::start(
        10_000,
        CheckStart {
            raw: false,
            ..start_of(&quiet)
        },
    );
    assert_eq!(loud_after(&mut c), PlaybackResult::Unknown);
}

#[test]
fn the_check_cannot_decide_while_a_noise_event_runs() {
    let quiet = Room::of(0.01).samples();
    let mut c = PlaybackCheck::start(
        10_000,
        CheckStart {
            noise_event: true,
            ..start_of(&quiet)
        },
    );
    assert_eq!(loud_after(&mut c), PlaybackResult::Unknown);
}

#[test]
fn the_check_cannot_decide_in_a_loud_or_unstable_room() {
    // the room is at the noise threshold (a white-noise machine)
    let mut c = check(&Room::of(0.12).samples(), true);
    assert_eq!(loud_after(&mut c), PlaybackResult::Unknown);
    // unstable: a crying child
    let crying: Vec<_> = (0..=10)
        .map(|i| (8_000 + i * 200, if i % 2 == 0 { 0.02 } else { 0.1 }))
        .collect();
    let mut c = check(&crying, true);
    assert_eq!(loud_after(&mut c), PlaybackResult::Unknown);
}

#[test]
fn the_check_cannot_decide_from_too_few_or_too_old_samples() {
    // too few samples before the chime
    let mut c = check(&Room::of(0.01).samples()[..4], true);
    assert_eq!(loud_after(&mut c), PlaybackResult::Unknown);
    // samples older than the baseline window do not count
    let old: Vec<_> = (0..=10).map(|i| (i * 200, 0.01)).collect();
    let mut c = check(&old, true);
    assert_eq!(loud_after(&mut c), PlaybackResult::Unknown);
}

#[test]
fn a_digital_silence_baseline_still_decides() {
    let mut c = check(&Room::of(0.0).samples(), true);
    Burst::room(at(10_000), ms(600), Room::of(0.02)).feed(&mut c);
    assert_eq!(c.finish(), PlaybackResult::Heard);
}

#[test]
fn a_talk_that_ends_early_decides_with_what_was_seen_and_the_result_is_final() {
    let mut c = check(&Room::of(0.01).samples(), true);
    Burst::room(at(10_000), ms(300), Room::of(0.011)).feed(&mut c);
    assert_eq!(c.finish(), PlaybackResult::Unconfirmed);
    Burst::room(at(10_400), ms(300), Room::of(0.5)).feed(&mut c);
    assert_eq!(c.finish(), PlaybackResult::Unconfirmed);
    assert_eq!(c.poll(99_000), Some(PlaybackResult::Unconfirmed));
}

#[test]
fn a_talk_aborted_before_any_sample_has_nothing_to_judge() {
    let mut c = check(&Room::of(0.01).samples(), true);
    assert_eq!(c.finish(), PlaybackResult::Unknown);
}

#[test]
fn samples_after_the_window_do_not_count() {
    let mut c = check(&Room::of(0.01).samples(), true);
    Burst::room(at(10_000), ms(600), Room::of(0.011)).feed(&mut c);
    c.voice_started(10_600);
    Burst::voiced(at(10_600), ms(3_000), Room::of(0.011)).feed(&mut c);
    // A loud sample 4 s into the voice is outside the 3 s window.
    c.sample(14_700, 0.9, Some(0.3));
    assert_eq!(c.poll(14_700), Some(PlaybackResult::Unconfirmed));
}

#[test]
fn levels_are_in_db_with_a_floor() {
    assert!((db(1.0) - 0.0).abs() < 1e-9);
    assert!((db(0.1) + 20.0).abs() < 1e-9);
    assert!((db(0.0) + 80.0).abs() < 1e-9);
    assert!((db(f64::NAN) + 80.0).abs() < 1e-9);
    assert_eq!(median(&[]), 0.0);
    assert_eq!(median(&[1.0, 3.0]), 2.0);
    assert_eq!(median(&[1.0, 2.0, 9.0]), 2.0);
}
