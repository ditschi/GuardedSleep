// aihealth: disable=primitive_obsession -- the helpers take clock readings and event numbers in ms and plain integers, like the fake-clock tests they serve
//! The parent's side of a re-report (`alarm-on-intermittent-crying`): a marked `noise_alert` of
//! the running event gives one short vibration and nothing else. The effect is matched by its
//! name in the debug text, `ShortVibration`, until the green slice fixes the variant.

use super::alert_sequence::{NOW, Run};
use super::child_state_visit::{tone_or_channel, vibrations};
use super::common::*;
use super::pause_end::{ended_within, paused_monitor, start_pause};
use crate::link::*;
use crate::protocol::{DataMessage, NoiseEventRef};
use crate::time::MonoMs;

const NONCE: u32 = 7;

fn event(seq: u32) -> NoiseEventRef {
    NoiseEventRef { nonce: NONCE, seq }
}

fn noise_alert(now: MonoMs, seq: u32, reopen: Option<bool>) -> DataMessage {
    DataMessage::NoiseAlert {
        rms: 0.5,
        t: now.as_millis() as f64,
        probe: false,
        event: Some(event(seq)),
        reopen,
    }
}

/// The baby's message arrives at `ms`; the events it caused, as debug text.
fn arrives(r: &mut Run, ms: u64, msg: DataMessage) -> String {
    r.advance_to(ms - 1);
    let mut out = Vec::new();
    clocked(&mut r.l, at(ms)).on_peer_message(msg, &mut out);
    let evs = events(out);
    let text = format!("{evs:?}");
    r.timeline.extend(evs.into_iter().map(|e| (ms, e)));
    text
}

fn full_alarm(r: &mut Run, ms: u64, seq: u32) -> String {
    arrives(r, ms, noise_alert(at(ms), seq, None))
}

fn re_report(r: &mut Run, ms: u64, seq: u32) -> String {
    arrives(r, ms, noise_alert(at(ms), seq, Some(true)))
}

/// A parent whose one event (number 1) started with a full alarm at 4.9 s.
fn after_a_full_alarm() -> Run {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    full_alarm(&mut r, 4_900, 1);
    r
}

#[test]
// spec: parent-alerts/short-vibration-in-the-running-event
fn a_re_report_of_the_running_event_gives_one_short_vibration() {
    let mut r = after_a_full_alarm();
    let first = re_report(&mut r, 50_900, 1);
    assert!(first.contains("ShortVibration"), "{first}");
    let second = re_report(&mut r, 90_900, 1);
    assert_eq!(second.matches("ShortVibration").count(), 1, "{second}");
}

#[test]
// spec: parent-alerts/short-vibration-in-the-running-event
fn a_re_report_does_not_extend_the_parents_event_window() {
    let mut r = after_a_full_alarm();
    re_report(&mut r, 100_000, 1);
    // 120 s after the full alarm the window is over; a re-report is no loud time of its own.
    full_alarm(&mut r, 125_000, 2);
    assert_eq!(r.l.watch.event.as_ref().map(|e| e.started), Some(125_000));
}

#[test]
// spec: parent-alerts/unknown-event-falls-back-to-a-normal-alert
fn a_re_report_of_an_unknown_event_is_a_normal_alert() {
    let mut r = after_a_full_alarm();
    let text = re_report(&mut r, 50_900, 9);
    assert!(text.contains("NoiseAlert"), "{text}");
    assert!(!text.contains("ShortVibration"), "{text}");
}

#[test]
// spec: parent-alerts/unknown-event-falls-back-to-a-normal-alert
fn a_re_report_of_an_event_whose_window_is_over_is_a_normal_alert() {
    let mut r = after_a_full_alarm();
    // The window of event 1 ended 120 s after its last loud sample.
    let text = re_report(&mut r, 4_900 + 130_000, 1);
    assert!(text.contains("NoiseAlert"), "{text}");
    assert!(!text.contains("ShortVibration"), "{text}");
}

#[test]
// spec: parent-alerts/unknown-event-falls-back-to-a-normal-alert
fn a_re_report_of_a_test_event_is_a_normal_alert() {
    let mut r = after_a_full_alarm();
    if let Some(e) = r.l.watch.event.as_mut() {
        e.test_end = Some(u64::MAX);
    }
    let text = re_report(&mut r, 50_900, 1);
    assert!(text.contains("NoiseAlert"), "{text}");
    assert!(!text.contains("ShortVibration"), "{text}");
}

#[test]
// spec: parent-alerts/paused-parent-gets-nothing-and-no-breakthrough
fn re_reports_during_a_pause_give_nothing_and_never_end_it() {
    let mut r = paused_monitor();
    // The full alarm that names event 1 arrives in the pause; one loud report is no breakthrough.
    full_alarm(&mut r, 5_000, 1);
    for ms in (10_000..=120_000).step_by(5_000) {
        let text = re_report(&mut r, ms, 1);
        assert!(!text.contains("ShortVibration"), "{text}");
    }
    // The pause is not ended by breakthrough; its own quiet rule only ends it 120 s after the
    // one loud report.
    r.advance_to(124_000);
    assert_eq!(ended_within(&r, 0, 124_000), vec![]);
}

#[test]
// spec: parent-alerts/no-vibration-while-talking-or-listening
fn no_short_vibration_while_the_parent_listens_live() {
    let mut r = after_a_full_alarm();
    r.input_at(at(20_000), LinkInput::SetListen { enabled: true });
    let while_listening = re_report(&mut r, 50_900, 1);
    assert!(
        !while_listening.contains("ShortVibration"),
        "{while_listening}"
    );
}

#[test]
// spec: parent-alerts/no-vibration-while-talking-or-listening
fn a_live_listen_alone_keeps_the_parent_calm() {
    let mut r = after_a_full_alarm();
    // The intent without a reaction, so only the listen operand can keep the parent calm.
    r.l.watch.listen_intent = true;
    let text = re_report(&mut r, 50_900, 1);
    assert!(!text.contains("ShortVibration"), "{text}");
}

#[test]
// spec: parent-alerts/no-vibration-while-talking-or-listening
fn a_running_talk_alone_keeps_the_parent_calm() {
    let mut r = after_a_full_alarm();
    r.l.hold_talk_for_test();
    let text = re_report(&mut r, 50_900, 1);
    assert!(!text.contains("ShortVibration"), "{text}");
}

#[test]
// spec: parent-alerts/paused-parent-gets-nothing-and-no-breakthrough
fn a_pause_alone_keeps_the_parent_calm() {
    let mut r = after_a_full_alarm();
    r.input_at(at(10_000), start_pause());
    let text = re_report(&mut r, 50_900, 1);
    assert!(!text.contains("ShortVibration"), "{text}");
}

#[test]
// spec: parent-alerts/no-vibration-while-talking-or-listening
fn no_short_vibration_in_an_event_a_talk_took_part_in() {
    let mut r = after_a_full_alarm();
    // A granted talk marks the running event as talked (`talk_granted`); a live talk
    // needs a verified link, which this fake-clock setup does not have.
    if let Some(e) = r.l.watch.event.as_mut() {
        e.talked = true;
    }
    let text = re_report(&mut r, 50_900, 1);
    assert!(!text.contains("ShortVibration"), "{text}");
}

#[test]
// spec: parent-alerts/old-parent-device
fn a_noise_alert_without_the_marker_is_a_full_alarm_as_before() {
    let mut r = after_a_full_alarm();
    // Same number, no marker: what an old baby sends for its running event.
    let text = full_alarm(&mut r, 50_900, 1);
    assert!(text.contains("NoiseAlert"), "{text}");
    assert!(!text.contains("ShortVibration"), "{text}");
}

/// Event `seq` opens at `open` and re-reports every 5 s until `to`: nothing it does vibrates or
/// sounds, whatever the alerts before it did.
fn assert_calm_event(r: &mut Run, seq: u32, open: u64, to: u64) {
    let before = (vibrations(r), tone_or_channel(r));
    full_alarm(r, open, seq);
    for ms in (open + 5_000..=to).step_by(5_000) {
        let text = re_report(r, ms, seq);
        assert!(!text.contains("ShortVibration"), "{text}");
    }
    r.advance_to(to + 1_000);
    assert_eq!(
        (vibrations(r), tone_or_channel(r)),
        before,
        "{:?}",
        r.timeline
    );
}

#[test]
// spec: parent-alerts/paused-parent-gets-nothing-and-no-breakthrough
fn a_quiet_without_an_alert_keeps_the_re_reports_of_an_event_that_opens_in_it_calm() {
    let mut r = paused_monitor();
    assert_calm_event(&mut r, 1, 5_000, 40_000);
}

#[test]
// spec: parent-alerts/paused-parent-gets-nothing-and-no-breakthrough
fn a_new_event_in_a_quiet_that_began_during_an_older_one_keeps_its_re_reports_calm() {
    let mut r = after_a_full_alarm();
    r.input_at(at(10_000), start_pause());
    // The first event's window is over long before the second one opens in the same Quiet.
    assert_calm_event(&mut r, 2, 150_000, 185_000);
}

#[test]
// spec: parent-alerts/paused-parent-gets-nothing-and-no-breakthrough
fn a_restored_quiet_keeps_the_re_reports_of_an_event_that_opens_afterwards_calm() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(1_000), LinkInput::RestorePause { until_ms: 600_000 });
    assert_calm_event(&mut r, 1, 5_000, 40_000);
}
