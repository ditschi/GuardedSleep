//! Inputs that belong to one role, and the parent noise event.

use super::common::*;
use crate::link::constants::NOISE_EVENT_QUIET_MS;
use crate::link::constants::NOISE_RECENT_MS;
use crate::link::*;
use crate::protocol::Role;

#[test]
fn talk_inputs_belong_to_their_role_and_need_a_link() {
    let (mut baby, _) = started(Role::Baby);
    assert!(
        baby.handle(1, LinkInput::SetTalk { pressed: true })
            .is_empty()
    );
    assert!(baby.handle(2, LinkInput::TalkMicAttached).is_empty());
    let (mut parent, _) = started(Role::Parent);
    for input in [
        LinkInput::SetTalk { pressed: true },
        LinkInput::AlertPreemptsTalk,
        LinkInput::TalkMicFailed,
        LinkInput::TalkChimeDone { attempt: 1 },
        LinkInput::TalkRtpOutsideGrant { attempt: 1 },
        LinkInput::SetTalkMuted { muted: true },
    ] {
        let out = parent.handle(3, input);
        assert!(
            !out.iter().any(|a| matches!(
                a,
                LinkAction::SetTalkMic { .. }
                    | LinkAction::PlayTalkChime { .. }
                    | LinkAction::SetTalkPlayback { .. }
                    | LinkAction::SetPlaybackDucked { .. }
            )),
            "{out:?}"
        );
    }
    // A parent without a verified attempt has no talk and sends nothing.
    assert!(!parent.parent_talking());
}

#[test]
fn only_the_parent_snoozes_and_requests() {
    let (mut l, _) = started(Role::Baby);
    l.handle(
        1,
        LinkInput::SetSnooze {
            until_ms: Some(10_000),
        },
    );
    assert!(l.watch.snooze_until.is_none());
    assert!(l.handle(2, LinkInput::RequestProbe).is_empty());
    assert!(l.handle(3, LinkInput::RequestQuiet).is_empty());
    let (mut p, _) = started(Role::Parent);
    p.handle(
        1,
        LinkInput::SetSnooze {
            until_ms: Some(10_000),
        },
    );
    assert_eq!(p.watch.snooze_until, Some(10_000));
    p.handle(2, LinkInput::SetSnooze { until_ms: None });
    assert_eq!(p.watch.snooze_until, None);
}

#[test]
fn only_the_parent_runs_the_escalation_timer() {
    let (mut b, _) = started(Role::Baby);
    b.handle(
        1,
        LinkInput::SetNoiseEscalation {
            after_ms: Some(60_000),
        },
    );
    assert!(b.watch.escalate_after.is_none());
    let (mut p, _) = started(Role::Parent);
    p.handle(
        1,
        LinkInput::SetNoiseEscalation {
            after_ms: Some(500),
        },
    );
    assert_eq!(p.watch.escalate_after, None, "under one second is off");
    p.handle(
        2,
        LinkInput::SetNoiseEscalation {
            after_ms: Some(60_000),
        },
    );
    assert_eq!(p.watch.escalate_after, Some(60_000));
    assert_eq!(p.watch.armed_at, 2);
}

#[test]
fn listening_acknowledges_a_starting_event_and_the_snooze_restart_window() {
    let (mut p, _) = started(Role::Parent);
    p.handle(1, LinkInput::SetListen { enabled: true });
    clocked(&mut p, at(10)).on_noise_alert(false, &mut Vec::new());
    assert!(p.watch.event.as_ref().unwrap().acked);
    // Snooze restart: loud within the window restarts (acknowledged only by listening),
    // an older event is over.
    let (mut p, _) = started(Role::Parent);
    let hb = p.cfg.heartbeat_interval_ms;
    clocked(&mut p, at(10)).on_noise_alert(true, &mut Vec::new());
    clocked(&mut p, at(10 + NOISE_RECENT_MS + hb)).restart_snoozed_noise_event(&mut Vec::new());
    let e = p.watch.event.as_ref().unwrap();
    assert_eq!(
        (e.started, e.snooze_acked, e.acked),
        (10 + NOISE_RECENT_MS + hb, false, false)
    );
    clocked(&mut p, at(100_000)).on_noise_alert(true, &mut Vec::new());
    clocked(&mut p, at(100_000 + NOISE_RECENT_MS + hb + 1))
        .restart_snoozed_noise_event(&mut Vec::new());
    assert!(p.watch.event.is_none());
}

#[test]
fn noise_event_rules() {
    let (mut p, _) = started(Role::Parent);
    clocked(&mut p, at(10)).on_noise_alert(false, &mut Vec::new());
    let e = p.watch.event.as_ref().unwrap();
    assert_eq!((e.started, e.last_loud, e.snooze_acked), (10, 10, false));
    clocked(&mut p, at(60_000)).on_noise_alert(true, &mut Vec::new());
    let e = p.watch.event.as_ref().unwrap();
    assert_eq!((e.started, e.last_loud, e.snooze_acked), (10, 60_000, true));
    // Two quiet minutes later the next alert starts a new event.
    clocked(&mut p, at(60_000 + NOISE_EVENT_QUIET_MS)).on_noise_alert(false, &mut Vec::new());
    let e = p.watch.event.as_ref().unwrap();
    assert_eq!(
        (e.started, e.snooze_acked),
        (60_000 + NOISE_EVENT_QUIET_MS, false)
    );
    // A quiet event ends in housekeeping.
    let mut out = Vec::new();
    clocked(&mut p, at(60_000 + 2 * NOISE_EVENT_QUIET_MS)).noise_housekeeping(&mut out);
    assert!(p.watch.event.is_none());
    // The end is announced exactly once.
    assert_eq!(out.len(), 1);
}
