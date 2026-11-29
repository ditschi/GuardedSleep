//! Inputs that belong to one role, and the parent noise event.

use super::common::*;
use crate::link::*;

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
    assert!(l.snooze_until.is_none());
    assert!(l.handle(2, LinkInput::RequestProbe).is_empty());
    assert!(l.handle(3, LinkInput::RequestQuiet).is_empty());
    let (mut p, _) = started(Role::Parent);
    p.handle(
        1,
        LinkInput::SetSnooze {
            until_ms: Some(10_000),
        },
    );
    assert_eq!(p.snooze_until, Some(10_000));
    p.handle(2, LinkInput::SetSnooze { until_ms: None });
    assert_eq!(p.snooze_until, None);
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
    assert!(b.noise_escalate_after.is_none());
    let (mut p, _) = started(Role::Parent);
    p.handle(
        1,
        LinkInput::SetNoiseEscalation {
            after_ms: Some(500),
        },
    );
    assert_eq!(p.noise_escalate_after, None, "under one second is off");
    p.handle(
        2,
        LinkInput::SetNoiseEscalation {
            after_ms: Some(60_000),
        },
    );
    assert_eq!(p.noise_escalate_after, Some(60_000));
    assert_eq!(p.noise_armed_at, 2);
}

#[test]
fn listening_acknowledges_a_starting_event_and_the_snooze_restart_window() {
    let (mut p, _) = started(Role::Parent);
    p.handle(1, LinkInput::SetListen { enabled: true });
    p.on_noise_alert(10, false);
    assert!(p.noise_event.as_ref().unwrap().acked);
    // Snooze restart: loud within the window restarts (acknowledged only by listening),
    // an older event is over.
    let (mut p, _) = started(Role::Parent);
    let hb = p.cfg.heartbeat_interval_ms;
    p.on_noise_alert(10, true);
    p.restart_snoozed_noise_event(10 + NOISE_RECENT_MS + hb);
    let e = p.noise_event.as_ref().unwrap();
    assert_eq!(
        (e.started, e.snooze_acked, e.acked),
        (10 + NOISE_RECENT_MS + hb, false, false)
    );
    p.on_noise_alert(100_000, true);
    p.restart_snoozed_noise_event(100_000 + NOISE_RECENT_MS + hb + 1);
    assert!(p.noise_event.is_none());
}

#[test]
fn noise_event_rules() {
    let (mut p, _) = started(Role::Parent);
    p.on_noise_alert(10, false);
    let e = p.noise_event.as_ref().unwrap();
    assert_eq!((e.started, e.last_loud, e.snooze_acked), (10, 10, false));
    p.on_noise_alert(60_000, true);
    let e = p.noise_event.as_ref().unwrap();
    assert_eq!((e.started, e.last_loud, e.snooze_acked), (10, 60_000, true));
    // Two quiet minutes later the next alert starts a new event.
    p.on_noise_alert(60_000 + NOISE_EVENT_QUIET_MS, false);
    let e = p.noise_event.as_ref().unwrap();
    assert_eq!(
        (e.started, e.snooze_acked),
        (60_000 + NOISE_EVENT_QUIET_MS, false)
    );
    // A quiet event ends in housekeeping.
    let mut out = Vec::new();
    p.noise_housekeeping(60_000 + 2 * NOISE_EVENT_QUIET_MS, &mut out);
    assert!(p.noise_event.is_none());
    assert!(out.is_empty());
}
