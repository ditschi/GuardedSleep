//! A pause closes the gentle window (`talk-then-listen`, design D4, requirement "A pause closes
//! the gentle window"): the pause banner and the gentle-alerts banner never show together, and
//! a window closed this way is not restored. Only a later quiet end opens a new one.

use super::alert_sequence::{NOW, Run};
use super::common::at;
use super::pause::alerts_started;
use super::pause_end::start_pause;
use super::soft_window::{a_run, soft_windows};
use crate::link::constants::SOFT_WINDOW_MS;
use crate::link::*;

/// The pause starts this long after the quiet end that opened the window ("03:45" in a window
/// that runs until "03:50": halfway through the 10 minutes).
const PAUSE_AFTER_MS: u64 = 300_000;
/// A loud report during the pause, so that a quiet end can follow.
const NOISE_AFTER_MS: u64 = 10_000;
/// The quiet end comes 2 minutes after that loud report.
const QUIET_AFTER_MS: u64 = 120_000;

/// A run whose gentle window is open; the pause starts inside it. Returns the run, the pause
/// start and the window end.
fn paused_in_window() -> (Run, u64, u64) {
    let (mut r, ended) = a_run(&[(NOW, NOW)]);
    let until = ended + SOFT_WINDOW_MS;
    let start = ended + PAUSE_AFTER_MS;
    r.input_at(at(start), start_pause());
    (r, start, until)
}

/// Events about the soft window that were emitted at or after `from_ms`.
fn soft_window_events_from(r: &Run, from_ms: u64) -> Vec<&LinkEvent> {
    r.timeline
        .iter()
        .filter(|(t, e)| {
            *t >= from_ms
                && matches!(
                    e,
                    LinkEvent::SoftWindowOpened { .. } | LinkEvent::SoftWindowClosed
                )
        })
        .map(|(_, e)| e)
        .collect()
}

#[test]
// spec: parent-alerts/pause-during-the-gentle-window-shows-one-banner
fn a_pause_inside_the_window_closes_it_and_says_so() {
    let (r, start, until) = paused_in_window();
    assert!(start < until);
    assert_eq!(r.l.watch.soft.until, None, "the window is closed");
    // The platform persists the state from this event, so a close must be announced.
    assert_eq!(
        soft_window_events_from(&r, start),
        vec![&LinkEvent::SoftWindowClosed]
    );
}

#[test]
// spec: parent-alerts/quiet-end-after-a-pause-in-the-window-reopens-it
fn a_quiet_end_after_a_pause_in_the_window_opens_a_new_one() {
    let (mut r, start, _) = paused_in_window();
    r.noise_alert_at(at(start + NOISE_AFTER_MS));
    r.advance_to(start + NOISE_AFTER_MS + QUIET_AFTER_MS + 5_000);
    let ended = start + NOISE_AFTER_MS + QUIET_AFTER_MS;
    let opened = soft_windows(&r);
    assert_eq!(
        opened.last(),
        Some(&(ended, ended + SOFT_WINDOW_MS)),
        "{opened:?}"
    );
    assert_eq!(
        r.l.watch.soft.until,
        Some(ended + SOFT_WINDOW_MS),
        "the new window is open"
    );
    // The close came first, then the new window: the platform ends with the new end.
    assert!(
        matches!(
            soft_window_events_from(&r, start).as_slice(),
            [
                LinkEvent::SoftWindowClosed,
                LinkEvent::SoftWindowOpened { .. }
            ]
        ),
        "{:?}",
        r.timeline
    );
}

#[test]
fn a_pause_without_an_open_window_emits_no_close() {
    let mut r = Run::quiet(&[(NOW, NOW)]);
    r.input_at(at(0), start_pause());
    assert_eq!(soft_window_events_from(&r, 0), Vec::<&LinkEvent>::new());
}

#[test]
// spec: parent-alerts/end-after-a-pause-in-the-window-leaves-it-closed
fn end_after_a_pause_in_the_window_leaves_it_closed_and_the_next_alert_is_full() {
    let (mut r, start, until) = paused_in_window();
    let end = start + 120_000;
    assert!(end < until, "the End comes inside the old window");
    r.input_at(at(end), LinkInput::EndPause);
    assert_eq!(r.l.watch.soft.until, None);
    let noise = end + 5_000;
    r.noise_alert_at(at(noise));
    r.advance_to(noise + 3_000);
    let started: Vec<_> = alerts_started(&r)
        .into_iter()
        .filter(|(t, _, _)| *t >= noise)
        .collect();
    assert!(
        matches!(started.as_slice(), [(t, _, false)] if *t == noise),
        "{started:?}"
    );
}

#[test]
// spec: parent-alerts/restart-during-a-pause-restores-no-window-failure
fn a_restart_during_a_pause_restores_no_window() {
    let (r, start, _) = paused_in_window();
    // What the platform persisted is the core's own end; a restart feeds it back at start.
    let persisted = r.l.watch.soft.until;
    let mut restarted = Run::quiet(&[(NOW, NOW)]);
    if let Some(until_ms) = persisted {
        restarted.input_at(at(start + 1_000), LinkInput::RestoreSoftWindow { until_ms });
    }
    let noise = start + 2_000;
    restarted.noise_alert_at(at(noise));
    restarted.advance_to(noise + 3_000);
    let started = alerts_started(&restarted);
    assert!(
        matches!(started.as_slice(), [(t, _, false)] if *t == noise),
        "{started:?}"
    );
}

#[test]
// spec: parent-alerts/pause-a-soft-alert
fn pausing_a_running_soft_alert_stops_its_chain_and_the_tone_never_comes() {
    let (mut r, ended) = a_run(&[(NOW, NOW)]);
    let start = ended + 120_000;
    for t in (start..=start + 5_000).step_by(1_000) {
        r.noise_alert_at(at(t));
    }
    let pause_at = start + 5_000;
    r.input_at(at(pause_at), start_pause());
    r.advance_to(pause_at + 60_000);
    let started: Vec<_> = alerts_started(&r)
        .into_iter()
        .filter(|(t, _, _)| *t >= start)
        .collect();
    assert!(matches!(started.as_slice(), [(_, _, true)]), "{started:?}");
    let tones: Vec<_> = r.tones().into_iter().filter(|(t, _)| *t >= start).collect();
    assert_eq!(tones, vec![], "no tone, even with the noise going on");
    let pause_start = r.timeline.iter().find_map(|(t, e)| match e {
        LinkEvent::PauseStarted { until_ms, .. } if *t == pause_at => Some(*until_ms),
        _ => None,
    });
    assert_eq!(pause_start, Some(pause_at + 600_000));
}
