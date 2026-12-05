//! Random input sequences: no panic, never two live attempts, no action for a dead attempt.

use std::collections::HashSet;

use crate::frames::*;
use guardedsleep_core::link::{Link, LinkAction, LinkConfig, LinkInput, LinkState};
use guardedsleep_core::pairing::encode_psk;
use guardedsleep_core::protocol::{DeviceStatus, IceCandidate, Role};
use proptest::prelude::*;
use serde_json::json;

fn server_text() -> impl Strategy<Value = String> {
    let id = prop::sample::select(vec!["a", "b", "c", "x"]);
    let aid = prop::sample::select(AIDS.to_vec());
    let sdp_type = prop::sample::select(vec!["offer", "answer"]);
    prop_oneof![
        1 => Just(welcome_frame(&room())),
        1 => Just(welcome_frame("other")),
        3 => members_choice(&[
            &[("a", "baby"), ("b", "parent")],
            &[("a", "baby")],
            &[("b", "parent"), ("a", "baby"), ("c", "parent")],
        ]),
        1 => Just(json!({"type":"pong"}).to_string()),
        1 => error_choice(vec!["BABY_TAKEN", "PARENT_CAP", "NOT_JOINED", "UNSUPPORTED_PROTOCOL", "RATE_LIMITED"]),
        1 => (id.clone(), aid.clone(), sdp_type).prop_map(|(from, aid, t)| {
            let payload = json!({"type":"sdp","aid":aid,"sdp":{"type":t,"sdp":sdp(FP_AABB)}});
            signal_frame(from, payload)
        }),
        1 => (id.clone(), aid.clone()).prop_map(|(from, aid)| signal_frame(from, ice_payload(aid))),
        1 => (id.clone(), aid).prop_map(|(from, aid)| signal_frame(from, request_offer_payload(aid))),
        1 => id.prop_map(|from| signal_frame(from, stop_notice_payload())),
        1 => ".{0,40}",
    ]
}

fn data_text() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(json!({"type":"heartbeat","v":3,"t":1,"seq":1}).to_string()),
        Just(json!({"type":"pair_proof","v":3,"mac":"0".repeat(64)}).to_string()),
        Just(json!({"type":"stop_notice","v":3}).to_string()),
        Just(json!({"type":"quiet_request","v":3}).to_string()),
        Just(json!({"type":"listen","v":3,"enabled":true}).to_string()),
        Just(json!({"type":"probe_test","v":3,"t":1}).to_string()),
        Just(json!({"type":"device_status","v":3,"battery_pct":3,"charging":false}).to_string()),
        Just(json!({"type":"missed_events","v":3,"count":1,"max_rms":0.5,"complete":true,"down_ms":9}).to_string()),
        Just(json!({"type":"noise_alert","v":3,"rms":0.5,"t":1}).to_string()),
        ".{0,40}",
    ]
}

fn attempt_handle() -> std::ops::Range<u32> {
    0u32..5
}

/// Session control and everything the signaling server can say (8 alternatives).
fn session_input() -> impl Strategy<Value = LinkInput> {
    prop_oneof![
        any::<u64>().prop_map(|entropy| LinkInput::Start { entropy }),
        Just(LinkInput::Stop),
        Just(LinkInput::AcknowledgeAlarm),
        Just(LinkInput::AcknowledgePeerStopped),
        Just(LinkInput::NetworkAvailable),
        Just(LinkInput::MailboxOpened { id: 0 }),
        Just(LinkInput::MailboxClosed {
            id: 0,
            reason: "closed".into()
        }),
        server_text().prop_map(|text| LinkInput::MailboxFrame { id: 0, bytes: text }),
    ]
}

/// What the WebRTC stack reports about an attempt (7 alternatives).
fn attempt_input() -> impl Strategy<Value = LinkInput> {
    let fingerprint = prop::sample::select(vec![FP_AABB, "AA:BB", ""]);
    let pc_state = prop::sample::select(vec!["connected", "disconnected", "failed", "closed"]);
    prop_oneof![
        (
            attempt_handle(),
            prop::sample::select(vec!["offer", "answer"])
        )
            .prop_map(|(attempt, t)| LinkInput::AttemptLocalDescription {
                attempt,
                sdp_type: t.into(),
                sdp: sdp(FP_CCDD),
            }),
        attempt_handle().prop_map(|attempt| LinkInput::AttemptLocalIce {
            attempt,
            candidate: IceCandidate {
                candidate: "c".into(),
                sdp_mid: None,
                sdp_m_line_index: None,
            },
        }),
        attempt_handle().prop_map(|attempt| LinkInput::AttemptDataOpen { attempt }),
        (attempt_handle(), data_text())
            .prop_map(|(attempt, text)| LinkInput::AttemptDataMessage { attempt, text }),
        attempt_handle().prop_map(|attempt| LinkInput::AttemptDataClosed { attempt }),
        (attempt_handle(), fingerprint).prop_map(|(attempt, fp)| {
            LinkInput::AttemptDtlsFingerprint {
                attempt,
                fingerprint: fp.into(),
            }
        }),
        (attempt_handle(), pc_state).prop_map(|(attempt, s)| LinkInput::AttemptPcState {
            attempt,
            state: s.into(),
        }),
    ]
}

/// The platform's own events and the parent's controls (13 alternatives, three of them ticks).
fn device_input() -> impl Strategy<Value = LinkInput> {
    prop_oneof![
        (-1.0f64..2.0).prop_map(|rms| LinkInput::AudioLevel { rms }),
        Just(LinkInput::AudioLevel { rms: f64::NAN }),
        (0u8..=120, any::<bool>()).prop_map(|(b, c)| LinkInput::DeviceStatus {
            status: DeviceStatus {
                battery_pct: Some(b),
                charging: Some(c),
                ..Default::default()
            }
        }),
        any::<bool>().prop_map(|enabled| LinkInput::SetListen { enabled }),
        Just(LinkInput::RequestProbe),
        Just(LinkInput::RequestQuiet),
        (0u64..500_000, any::<bool>()).prop_map(|(duration_ms, undo_extended)| {
            LinkInput::StartPause {
                duration_ms,
                undo_extended,
            }
        }),
        (0u64..500_000).prop_map(|duration_ms| LinkInput::ChangePause { duration_ms }),
        Just(LinkInput::EndPause),
        Just(LinkInput::UndoPause),
        prop::option::of(0u64..500_000)
            .prop_map(|after_ms| LinkInput::SetNoiseEscalation { after_ms }),
        Just(LinkInput::AcknowledgeNoise),
        Just(LinkInput::QuietApplied {
            state: DeviceStatus::default()
        }),
        Just(LinkInput::Tick),
        Just(LinkInput::Tick),
        Just(LinkInput::Tick),
    ]
}

/// The groups are weighted by their size, so every single input stays equally likely.
fn input() -> impl Strategy<Value = LinkInput> {
    prop_oneof![8 => session_input(), 7 => attempt_input(), 13 => device_input()]
}

/// Tracks the live attempts a link announces and checks what it may do with them.
#[derive(Default)]
struct LiveAttempts(HashSet<u32>);

impl LiveAttempts {
    fn apply(&mut self, action: LinkAction) {
        match action {
            LinkAction::CreateAttempt { attempt, .. } => {
                assert!(
                    self.0.is_empty(),
                    "create_attempt {attempt} while {:?} is live",
                    self.0
                );
                self.0.insert(attempt);
            }
            LinkAction::CloseAttempt { attempt } => {
                assert!(
                    self.0.remove(&attempt),
                    "close_attempt for non-live {attempt}"
                );
            }
            LinkAction::CreateOffer { attempt }
            | LinkAction::CreateAnswer { attempt }
            | LinkAction::SetRemoteDescription { attempt, .. }
            | LinkAction::AddIceCandidate { attempt, .. }
            | LinkAction::SendData { attempt, .. } => {
                assert!(
                    self.0.contains(&attempt),
                    "action for non-live attempt {attempt}"
                );
            }
            _ => {}
        }
    }
}

/// Also the invariant of "only an unverified baby offers" (see the two tests below).
fn run(role: Role, steps: Vec<(u64, LinkInput)>) {
    let mut link = Link::new(LinkConfig::with_defaults(
        role,
        encode_psk(&PSK),
        &[9u8; 32],
    ))
    .unwrap();
    let mut live = LiveAttempts::default();
    let mut now = 0u64;
    for (dt, input) in steps {
        now = now.saturating_add(dt);
        let was_connected = link
            .status()
            .is_some_and(|status| status.state == LinkState::Connected);
        let mut closed_in_step = false;
        for a in link.handle(now, input) {
            match &a {
                LinkAction::CloseAttempt { .. } => closed_in_step = true,
                LinkAction::CreateOffer { attempt } => {
                    assert_eq!(role, Role::Baby, "a parent emitted create_offer {attempt}");
                    assert!(
                        !was_connected || closed_in_step,
                        "a baby with a verified attempt emitted create_offer {attempt}"
                    );
                }
                _ => {}
            }
            live.apply(a);
        }
        assert!(live.0.len() <= 1);
        assert_eq!(link.live_attempt().is_some(), !live.0.is_empty());
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 300, .. ProptestConfig::default() })]

    #[test]
    fn baby_never_panics_and_never_has_two_live_attempts(
        steps in prop::collection::vec((0u64..40_000, input()), 0..80)
    ) {
        // spec: link-supervision/only-an-unverified-baby-offers
        run(Role::Baby, steps);
    }

    #[test]
    fn parent_never_panics_and_never_has_two_live_attempts(
        steps in prop::collection::vec((0u64..40_000, input()), 0..80)
    ) {
        run(Role::Parent, steps);
    }
}
