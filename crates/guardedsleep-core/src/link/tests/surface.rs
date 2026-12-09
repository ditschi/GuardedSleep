//! JSON round trips of the input, action and event surface and the message-key list.

use crate::invite::InviteMailbox;
use crate::link::*;
use crate::mailbox::MailboxKind;
use crate::pairing::ParentSecret;
use crate::protocol::DeviceStatus;
use crate::protocol::IceCandidate;
use crate::protocol::PlaybackResult;
use crate::talk::{TalkLevel, TalkState};
use serde_json::json;

/// The lifecycle and mailbox inputs.
fn link_inputs() -> Vec<LinkInput> {
    vec![
        LinkInput::Start { entropy: 1 },
        LinkInput::Stop,
        LinkInput::AcknowledgeAlarm,
        LinkInput::NetworkAvailable,
        LinkInput::MailboxOpened { id: 0 },
        LinkInput::MailboxFrame {
            id: 0,
            bytes: "x".into(),
        },
        LinkInput::MailboxClosed {
            id: 0,
            reason: "closed".into(),
        },
        LinkInput::Tick,
    ]
}

/// The inputs about an attempt.
fn attempt_inputs() -> Vec<LinkInput> {
    vec![
        LinkInput::AttemptLocalDescription {
            attempt: 1,
            sdp_type: "offer".into(),
            sdp: "v=0".into(),
        },
        LinkInput::AttemptLocalIce {
            attempt: 1,
            candidate: IceCandidate {
                candidate: "c".into(),
                sdp_mid: None,
                sdp_m_line_index: Some(0),
            },
        },
        LinkInput::AttemptDataOpen { attempt: 1 },
        LinkInput::AttemptDataMessage {
            attempt: 1,
            text: "t".into(),
        },
        LinkInput::AttemptDataClosed { attempt: 1 },
        LinkInput::AttemptDtlsFingerprint {
            attempt: 1,
            fingerprint: "AB:CD".into(),
        },
        LinkInput::AttemptPcState {
            attempt: 1,
            state: "failed".into(),
        },
        LinkInput::AttemptIceStats {
            attempt: 1,
            stats: IceStats {
                rtt_ms: None,
                consent_sent: 0,
                consent_received: 0,
                local_candidate_type: None,
                network: None,
            },
        },
        LinkInput::AttemptRtpStats {
            attempt: 1,
            lost: 0,
            received: 0,
        },
    ]
}

/// The audio, status and parent-control inputs.
fn device_inputs() -> Vec<LinkInput> {
    vec![
        LinkInput::AudioLevel { rms: 0.5 },
        LinkInput::DeviceStatus {
            status: DeviceStatus {
                battery_pct: Some(50),
                ..Default::default()
            },
        },
        LinkInput::SetListen { enabled: true },
        LinkInput::RequestProbe,
        LinkInput::StartPause {
            duration_ms: 5,
            undo_extended: false,
        },
        LinkInput::EndPause,
        LinkInput::AcknowledgeNoise,
        LinkInput::RequestQuiet,
        LinkInput::QuietApplied {
            state: DeviceStatus::default(),
        },
        LinkInput::QuietSendLeak { kbps: 12 },
        LinkInput::AudioResumeFailed,
    ]
}

/// The value goes to JSON and back unchanged.
fn assert_round_trip<T>(value: &T)
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let v = serde_json::to_value(value).unwrap();
    assert_eq!(&serde_json::from_value::<T>(v).unwrap(), value);
}

#[test]
fn surface_types_round_trip_through_their_json_contract() {
    let inputs = [link_inputs(), attempt_inputs(), device_inputs()].concat();
    for i in &inputs {
        assert!(serde_json::to_value(i).unwrap()["type"].is_string());
        assert_round_trip(i);
    }
    let v = serde_json::to_value(LinkInput::AcknowledgeAlarm).unwrap();
    assert_eq!(v, json!({"type": "acknowledge_alarm"}));
    let status = LinkStatus {
        state: LinkState::PeerStopped,
        level: 0,
        key: None,
        cause: None,
        acknowledged_until: None,
        last_alive_ms: Some(1_234),
        down_since_ms: None,
        next_level_at_ms: None,
    };
    let v = serde_json::to_value(LinkEvent::Status {
        status: status.clone(),
    })
    .unwrap();
    assert_eq!(v["status"]["state"], "peer_stopped");
    assert_eq!(
        serde_json::from_value::<LinkEvent>(v).unwrap(),
        LinkEvent::Status { status }
    );
    let a = LinkAction::Emit {
        event: LinkEvent::NoiseAlert {
            rms: 0.5,
            probe: false,
            event_id: 2,
            continued: true,
        },
    };
    assert_round_trip(&a);
    let ended = LinkAction::Emit {
        event: LinkEvent::NoiseEnded {
            event_id: 2,
            last_loud_ms: 5,
            ended_ms: 125_000,
            reacted: true,
        },
    };
    assert_round_trip(&ended);
}

fn talk_inputs() -> Vec<LinkInput> {
    vec![
        LinkInput::SetTalk { pressed: true },
        LinkInput::TalkMicAttached,
        LinkInput::TalkMicFailed,
        LinkInput::AlertPreemptsTalk,
        LinkInput::TalkChimeDone { attempt: 3 },
        LinkInput::SetTalkBack {
            enabled: true,
            level: TalkLevel::new(70),
            chime: false,
        },
        LinkInput::TalkSettingsOpened,
        LinkInput::SetTalkMuted { muted: true },
        LinkInput::SetRawCapture { raw: true },
        LinkInput::TalkRtpOutsideGrant { attempt: 3 },
        LinkInput::TalkLevel { rms: 0.25 },
    ]
}

fn talk_actions() -> Vec<LinkAction> {
    vec![
        LinkAction::SetTalkMic {
            attempt: 1,
            enabled: true,
        },
        LinkAction::SetPlaybackDucked {
            attempt: 1,
            ducked: true,
        },
        LinkAction::PlayTalkChime {
            attempt: 1,
            level: TalkLevel::new(50),
        },
        LinkAction::SetTalkPlayback {
            attempt: 1,
            enabled: true,
            level: TalkLevel::new(10),
            fade_in_ms: 800,
            until_ms: 30_000,
        },
    ]
}

fn talk_events() -> Vec<LinkEvent> {
    vec![
        LinkEvent::TalkChanged {
            state: TalkState::Requesting,
        },
        LinkEvent::TalkActive {
            active: false,
            duration_ms: 4_000,
        },
        LinkEvent::NoisePaused { paused: true },
        LinkEvent::TalkPlayback {
            result: PlaybackResult::Unconfirmed,
        },
    ]
}

#[test]
fn talk_back_inputs_round_trip_with_their_wire_names() {
    talk_inputs().iter().for_each(assert_round_trip);
    assert_eq!(
        serde_json::to_value(LinkInput::SetTalk { pressed: true }).unwrap(),
        json!({"type": "set_talk", "pressed": true})
    );
    assert_eq!(
        serde_json::to_value(LinkInput::SetTalkBack {
            enabled: true,
            level: TalkLevel::new(20),
            chime: true
        })
        .unwrap(),
        json!({"type": "set_talk_back", "enabled": true, "level": 20, "chime": true})
    );
}

#[test]
fn talk_back_actions_round_trip_and_print_their_fields() {
    let actions = talk_actions();
    actions.iter().for_each(assert_round_trip);
    // The hand-written Debug names every new variant with its fields.
    let shown: Vec<String> = actions.iter().map(|a| format!("{a:?}")).collect();
    assert!(shown[0].starts_with("SetTalkMic") && shown[0].contains("enabled: true"));
    assert!(shown[1].starts_with("SetPlaybackDucked") && shown[1].contains("ducked: true"));
    assert!(shown[2].starts_with("PlayTalkChime") && shown[2].contains("pct: 50"));
    assert!(shown[3].starts_with("SetTalkPlayback") && shown[3].contains("until_ms: 30000"));
}

#[test]
fn talk_back_events_round_trip() {
    talk_events().iter().for_each(assert_round_trip);
}

#[test]
fn message_keys_lists_every_ui_key() {
    let keys = message_keys();
    for k in [
        "pairing_key_mismatch",
        "update_required",
        "server_unreachable",
        "lan_unreachable",
        "peer_absent",
        "media_blocked",
        "wrong_key_attempt",
    ] {
        assert!(keys.contains(&k), "{k}");
    }
    let mut sorted = keys.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), keys.len());
}

#[test]
fn new_keys_are_listed_for_the_catalogue() {
    let keys = message_keys();
    for k in [
        "unknown_parent_attempt",
        "talk_audio_outside_grant",
        "clock_skew",
        "recovery_path_unavailable",
    ] {
        assert!(keys.contains(&k), "{k}");
    }
}

#[test]
fn new_events_round_trip_and_only_parent_pinned_carries_a_secret() {
    let events = vec![
        LinkEvent::ParentPinned {
            secret: ParentSecret { bytes: vec![7; 32] },
            window_until_s: Some(1_800_000_300),
        },
        LinkEvent::ParentConnected {
            name: "Pixel 8".into(),
        },
        LinkEvent::MailboxesUpdated {
            mailboxes: vec![InviteMailbox {
                kind: MailboxKind::Relay,
                url: "wss://relay.example".into(),
            }],
        },
        LinkEvent::Hint {
            key: "clock_skew".into(),
            active: true,
        },
    ];
    for e in events {
        let v = serde_json::to_value(&e).unwrap();
        assert_eq!(serde_json::from_value::<LinkEvent>(v.clone()).unwrap(), e);
        let has_secret = v.to_string().contains(&"07".repeat(32));
        assert_eq!(has_secret, matches!(e, LinkEvent::ParentPinned { .. }));
    }
    let debug = format!(
        "{:?}",
        LinkEvent::ParentPinned {
            secret: ParentSecret { bytes: vec![7; 32] },
            window_until_s: None,
        }
    );
    assert!(!debug.contains("0707") && !debug.contains("[7"), "{debug}");
}
