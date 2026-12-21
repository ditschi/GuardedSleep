//! When the measurement is asked (`adapt-alert-volume-to-surroundings`, requirement "Measure
//! before the parent's own sound"): before the warning tone and the audio, never for a channel
//! that is off, already listening, off the speaker or an event that continues.

use super::alert_sequence::{AFTER_60, NOW};
use super::ambient_scene::{Scene, live};
use crate::link::*;

fn with_setting(vibration: ChannelPlan, sound: ChannelPlan) -> Scene {
    let mut s = Scene::adapting();
    s.input(LinkInput::SetAlertSetting { vibration, sound });
    s
}

#[test]
// spec: parent-alerts/measure-before-the-tone
fn the_measurement_comes_first_then_the_tone_and_the_audio_follow_the_answer() {
    let mut s = with_setting(NOW, NOW);
    s.noise(0);
    // At the alert start: the request and the vibration, no tone, no audio.
    assert_eq!(s.requests(), vec![0]);
    assert_eq!(s.vibration_due(), vec![0]);
    assert_eq!(s.sound_due(), Vec::<u64>::new());
    assert_eq!(s.tones(), vec![]);
    s.run_to(1_000);
    s.input(LinkInput::AmbientFrames { values: live(0.08) });
    s.run_to(1_000);
    // The request is the first action of the whole log, the sound follows the answer.
    assert!(matches!(
        s.log.iter().find(|(_, a)| matches!(
            a,
            LinkAction::MeasureAmbient { .. }
                | LinkAction::Emit {
                    event: LinkEvent::AlertChannelDue {
                        channel: AlertChannel::Sound,
                        ..
                    }
                }
        )),
        Some((0, LinkAction::MeasureAmbient { window_ms: 1_000 }))
    ));
    assert_eq!(s.sound_due(), vec![1_000]);
    assert_eq!(s.tones().first(), Some(&(1_000, 2)));
}

#[test]
// spec: parent-alerts/sound-after-a-delay
fn vibrate_first_measures_at_60_s_and_not_at_the_start() {
    let mut s = with_setting(NOW, AFTER_60);
    s.noise(0);
    s.run_to(59_900);
    assert_eq!(s.requests(), Vec::<u64>::new());
    assert_eq!(s.vibration_due(), vec![0]);
    s.run_to(60_000);
    assert_eq!(s.requests(), vec![60_000]);
}

#[test]
// spec: parent-alerts/sound-is-off
fn without_sound_the_microphone_is_never_asked() {
    let off = ChannelPlan {
        on: false,
        delay_ms: 0,
    };
    assert_never_measured(with_setting(NOW, off), 120_000);
}

/// A noise at 0 ms and nothing measured and no sound until `until` ms.
fn assert_never_measured(mut s: Scene, until: u64) {
    s.noise(0);
    s.run_to(until);
    assert_eq!(s.requests(), Vec::<u64>::new());
    assert_eq!(s.sound_due(), Vec::<u64>::new());
}

#[test]
// spec: parent-alerts/already-listening
fn a_parent_who_is_listening_is_not_measured() {
    let mut s = Scene::adapting();
    s.input(LinkInput::SetListen { enabled: true });
    s.noise(0);
    s.run_to(5_000);
    assert_eq!(s.requests(), Vec::<u64>::new());
}

/// An adapting scene whose output is off the speaker, with a noise alert starting at 0.
fn off_speaker_alert() -> Scene {
    let mut s = Scene::adapting();
    s.input(LinkInput::SetFixedStartLevel { step: 2 });
    s.input(LinkInput::SetSpeakerRoute { speaker: false });
    s.noise(0);
    s
}

#[test]
// spec: parent-alerts/headphones-connected
fn off_the_speaker_nothing_is_measured_and_the_audio_starts_at_the_minimum() {
    let mut s = off_speaker_alert();
    s.run_to(3_000);
    assert_eq!(s.requests(), Vec::<u64>::new());
    assert_eq!(s.sound_due(), vec![0]);
    assert_eq!(s.steps().first().map(|(_, i)| *i), Some(0));
}

#[test]
// spec: parent-alerts/event-continues
fn noise_within_two_minutes_continues_the_event_without_a_new_request() {
    let mut s = Scene::answered_at(500);
    s.run_to(20_000);
    s.quiet();
    // A new noise message 60 s after the last report: still the same event.
    s.noise(80_000);
    s.run_to(90_000);
    assert_eq!(s.requests(), vec![0]);
}

#[test]
// spec: parent-alerts/measure-before-the-tone
fn a_talk_that_holds_the_microphone_is_never_measured_over() {
    let mut s = Scene::adapting();
    s.l.hold_talk_for_test();
    s.noise(0);
    s.run_to(3_000);
    assert_eq!(s.requests(), Vec::<u64>::new());
    // The talk holds the alert back: nothing sounds while the microphone is held.
    assert_eq!(s.sound_due(), Vec::<u64>::new());
}

#[test]
// spec: talk-back/alert-is-silent-only-while-the-talk-is-held
fn a_running_alert_is_silent_while_the_talk_is_held_and_goes_on_after_the_release() {
    let mut s = with_setting(NOW, NOW);
    s.l.hold_talk_for_test();
    s.noise(0);
    s.run_to(12_000);
    assert_eq!(
        s.vibration_due(),
        Vec::<u64>::new(),
        "no vibration while held"
    );
    assert_eq!(s.sound_due(), Vec::<u64>::new(), "no sound while held");
    assert_eq!(s.tones(), vec![], "no tone while held");
    // Released: the talk is no lasting acknowledgment, so the same alert starts its channels.
    s.l.release_talk_for_test();
    s.noise(12_000);
    s.run_to(13_000);
    assert!(
        !s.vibration_due().is_empty() || !s.requests().is_empty(),
        "the alert goes on after the release"
    );
}

#[test]
// spec: talk-back/alert-audio-after-a-talk-failure
fn the_alert_audio_after_a_talk_has_the_same_steps_and_tones_as_without_a_talk() {
    // The talk changes no output or level state of the parent core: the alert after it measures,
    // sounds and steps exactly as an alert in a run where no talk ever happened.
    let run = |talk_first: bool| {
        let mut s = with_setting(NOW, NOW);
        if talk_first {
            s.l.hold_talk_for_test();
            s.run_to(5_000);
            s.l.release_talk_for_test();
        }
        s.noise(5_000);
        s.run_to(6_000);
        s.input(LinkInput::AmbientFrames { values: live(0.08) });
        s.run_to(40_000);
        let shift = |v: Vec<(u64, u8)>| -> Vec<(u64, u8)> {
            v.into_iter().map(|(t, i)| (t - 5_000, i)).collect()
        };
        (shift(s.tones()), shift(s.steps()))
    };
    let (tones, steps) = run(false);
    assert!(!tones.is_empty(), "the reference alert sounds");
    assert_eq!(run(true), (tones, steps));
}

#[test]
// spec: parent-alerts/hearing-aids-disconnect-during-an-alert-failure
fn a_route_change_during_the_alert_keeps_the_sequence_at_its_step() {
    // The output moves from Bluetooth to the speaker (or back) while the sound plays: the route
    // only decides where a start is measured, so the volume steps never fall back.
    let mut s = off_speaker_alert();
    s.run_to(20_000);
    let before = s.steps();
    assert_eq!(before.first().map(|(_, i)| *i), Some(0));
    s.input(LinkInput::SetSpeakerRoute { speaker: true });
    s.run_to(40_000);
    let after = s.steps();
    assert!(
        after.starts_with(&before),
        "steps so far stay: {before:?} then {after:?}"
    );
    assert!(
        after.windows(2).all(|w| w[0].1 <= w[1].1),
        "a route change never lowers the step: {after:?}"
    );
    assert_eq!(
        s.requests(),
        Vec::<u64>::new(),
        "the running alert is not measured"
    );
}
