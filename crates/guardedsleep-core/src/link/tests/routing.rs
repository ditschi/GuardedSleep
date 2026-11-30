//! Every `LinkInput` reaches the grouped handler that owns it. The handlers of `handle.rs` end in
//! catch-all arms, so an input listed in the wrong group would be ignored without a trace; the
//! `routing_probe` record shows which handler each input entered and whether it fell through.

use super::common::*;
use crate::link::routing_probe::{self, Group, Visit};
use crate::link::*;
use crate::protocol::{DeviceStatus, IceCandidate, Role};
use crate::talk::TalkLevel;

/// A sample input of one variant, named like its `type` tag in JSON.
#[derive(Clone)]
pub struct InputCase {
    pub name: &'static str,
    pub input: LinkInput,
}

fn case(name: &'static str, input: LinkInput) -> InputCase {
    InputCase { name, input }
}

/// The lifecycle and mailbox inputs.
fn link_cases() -> Vec<InputCase> {
    vec![
        case("start", LinkInput::Start { entropy: 1 }),
        case("wall_clock", LinkInput::WallClock { unix_s: 1 }),
        case("stop", LinkInput::Stop),
        case("acknowledge_alarm", LinkInput::AcknowledgeAlarm),
        case(
            "acknowledge_peer_stopped",
            LinkInput::AcknowledgePeerStopped,
        ),
        case("network_available", LinkInput::NetworkAvailable),
        case("tick", LinkInput::Tick),
        case("mailbox_opened", LinkInput::MailboxOpened { id: 0 }),
        case(
            "mailbox_closed",
            LinkInput::MailboxClosed {
                id: 0,
                reason: "closed".into(),
            },
        ),
        case(
            "mailbox_frame",
            LinkInput::MailboxFrame {
                id: 0,
                bytes: "{}".into(),
            },
        ),
    ]
}

/// The inputs of the live attempt.
fn attempt_cases() -> Vec<InputCase> {
    let candidate = IceCandidate {
        candidate: "candidate:1".into(),
        sdp_mid: None,
        sdp_m_line_index: None,
    };
    vec![
        case(
            "attempt_local_description",
            LinkInput::AttemptLocalDescription {
                attempt: 1,
                sdp_type: "offer".into(),
                sdp: "v=0".into(),
            },
        ),
        case(
            "attempt_local_ice",
            LinkInput::AttemptLocalIce {
                attempt: 1,
                candidate,
            },
        ),
        case(
            "attempt_data_open",
            LinkInput::AttemptDataOpen { attempt: 1 },
        ),
        case(
            "attempt_data_message",
            LinkInput::AttemptDataMessage {
                attempt: 1,
                text: "{}".into(),
            },
        ),
        case(
            "attempt_data_closed",
            LinkInput::AttemptDataClosed { attempt: 1 },
        ),
        case(
            "attempt_dtls_fingerprint",
            LinkInput::AttemptDtlsFingerprint {
                attempt: 1,
                fingerprint: "AB:CD".into(),
            },
        ),
        case(
            "attempt_pc_state",
            LinkInput::AttemptPcState {
                attempt: 1,
                state: "connected".into(),
            },
        ),
    ]
}

/// The audio, status and parent-control inputs.
fn device_cases() -> Vec<InputCase> {
    vec![
        case("audio_level", LinkInput::AudioLevel { rms: 0.5 }),
        case(
            "device_status",
            LinkInput::DeviceStatus {
                status: DeviceStatus::default(),
            },
        ),
        case(
            "set_noise_gate",
            LinkInput::SetNoiseGate {
                threshold: 0.2,
                hold_ms: 3_000,
            },
        ),
        case("set_listen", LinkInput::SetListen { enabled: true }),
        case("request_probe", LinkInput::RequestProbe),
        case("set_snooze", LinkInput::SetSnooze { until_ms: Some(5) }),
        case(
            "set_noise_escalation",
            LinkInput::SetNoiseEscalation { after_ms: None },
        ),
        case("acknowledge_noise", LinkInput::AcknowledgeNoise),
        case("request_quiet", LinkInput::RequestQuiet),
        case(
            "quiet_applied",
            LinkInput::QuietApplied {
                state: DeviceStatus::default(),
            },
        ),
    ]
}

/// The talk-back inputs of both roles.
fn talk_cases() -> Vec<InputCase> {
    vec![
        case("set_talk", LinkInput::SetTalk { pressed: true }),
        case("talk_mic_attached", LinkInput::TalkMicAttached),
        case("talk_mic_failed", LinkInput::TalkMicFailed),
        case("alert_preempts_talk", LinkInput::AlertPreemptsTalk),
        case("talk_chime_done", LinkInput::TalkChimeDone { attempt: 1 }),
        case(
            "set_talk_back",
            LinkInput::SetTalkBack {
                enabled: true,
                level: TalkLevel::new(70),
                chime: false,
            },
        ),
        case("talk_settings_opened", LinkInput::TalkSettingsOpened),
        case("set_talk_muted", LinkInput::SetTalkMuted { muted: true }),
        case("set_raw_capture", LinkInput::SetRawCapture { raw: true }),
        case(
            "talk_rtp_outside_grant",
            LinkInput::TalkRtpOutsideGrant { attempt: 1 },
        ),
        case("talk_level", LinkInput::TalkLevel { rms: 0.25 }),
    ]
}

/// One sample of every `LinkInput` variant.
pub fn input_cases() -> Vec<InputCase> {
    [link_cases(), attempt_cases(), device_cases(), talk_cases()].concat()
}

/// The handler that owns `input`. No wildcard: a new variant fails to compile here, which is the
/// reminder to route it and to add a sample above.
fn group_of(input: &LinkInput) -> Group {
    match input {
        LinkInput::WallClock { .. } => Group::Handle,
        LinkInput::Start { .. }
        | LinkInput::Stop
        | LinkInput::AcknowledgeAlarm
        | LinkInput::AcknowledgePeerStopped
        | LinkInput::NetworkAvailable
        | LinkInput::Tick => Group::Lifecycle,
        LinkInput::MailboxOpened { .. }
        | LinkInput::MailboxClosed { .. }
        | LinkInput::MailboxFrame { .. } => Group::Mailbox,
        LinkInput::AttemptLocalDescription { .. }
        | LinkInput::AttemptLocalIce { .. }
        | LinkInput::AttemptDataOpen { .. }
        | LinkInput::AttemptDataMessage { .. }
        | LinkInput::AttemptDataClosed { .. }
        | LinkInput::AttemptDtlsFingerprint { .. }
        | LinkInput::AttemptPcState { .. } => Group::Attempt,
        LinkInput::AudioLevel { .. }
        | LinkInput::DeviceStatus { .. }
        | LinkInput::QuietApplied { .. }
        | LinkInput::SetNoiseGate { .. } => Group::Baby,
        LinkInput::SetListen { .. }
        | LinkInput::RequestProbe
        | LinkInput::SetSnooze { .. }
        | LinkInput::SetNoiseEscalation { .. }
        | LinkInput::AcknowledgeNoise
        | LinkInput::RequestQuiet => Group::Parent,
        LinkInput::SetTalk { .. }
        | LinkInput::TalkMicAttached
        | LinkInput::TalkMicFailed
        | LinkInput::AlertPreemptsTalk => Group::ParentTalk,
        LinkInput::TalkChimeDone { .. }
        | LinkInput::SetTalkBack { .. }
        | LinkInput::TalkSettingsOpened
        | LinkInput::SetTalkMuted { .. }
        | LinkInput::SetRawCapture { .. }
        | LinkInput::TalkRtpOutsideGrant { .. }
        | LinkInput::TalkLevel { .. } => Group::BabyTalk,
    }
}

/// The role whose link takes the inputs of `group`.
fn role_of(group: Group) -> Role {
    match group {
        Group::Baby | Group::BabyTalk => Role::Baby,
        _ => Role::Parent,
    }
}

/// A link in the mode that takes `input`: `start` only comes to an idle link, the rest to a
/// running one.
fn link_for(input: &LinkInput, role: Role) -> Link {
    if matches!(input, LinkInput::Start { .. }) {
        return Link::new(cfg(role)).unwrap();
    }
    started(role).0
}

/// What the handlers saw while `link` took `input`.
fn visits_of(mut link: Link, input: LinkInput) -> Vec<Visit> {
    routing_probe::take();
    link.handle(1, input);
    routing_probe::take()
}

#[test]
fn every_input_reaches_the_handler_that_owns_it() {
    let cases = input_cases();
    for InputCase { name, input } in cases {
        let group = group_of(&input);
        let link = link_for(&input, role_of(group));
        let visits = visits_of(link, input);
        let expected = Visit {
            group,
            ignored: false,
        };
        let handled = if group == Group::Handle {
            visits == [expected]
        } else {
            visits.first() == Some(&expected) && visits.iter().all(|v| !v.ignored)
        };
        assert!(handled, "{name} should be handled by {group:?}: {visits:?}");
    }
}

#[test]
fn the_samples_cover_each_variant_once() {
    let names: std::collections::BTreeSet<_> = input_cases().iter().map(|c| c.name).collect();
    assert_eq!(names.len(), input_cases().len(), "a sample name repeats");
    for InputCase { name, input } in input_cases() {
        let tag = serde_json::to_value(&input).unwrap()["type"].clone();
        assert_eq!(tag, name, "the sample is named after its type tag");
    }
}
