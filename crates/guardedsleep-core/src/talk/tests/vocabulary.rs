//! The constants, the talk levels and the JSON shape of the talk state.

use crate::protocol::TalkDenyReason;
use crate::talk::*;

#[test]
fn constants_match_the_design() {
    assert_eq!(TALK_MAX_MS, 30_000);
    assert_eq!(TALK_RATE_MS, 1_000);
    assert_eq!(TALK_ANSWER_TIMEOUT_MS, 3_000);
    assert_eq!(TALK_CHIME_TIMEOUT_MS, 1_500);
    assert_eq!(TALK_DRAIN_MS, 300);
    assert_eq!(TALK_NOISE_TAIL_MS, 2_000);
    assert_eq!(TALK_COOLDOWN_MIN_MS, 10_000);
    assert_eq!(TALK_BUDGET_MS, 90_000);
    assert_eq!(TALK_BUDGET_WINDOW_MS, 600_000);
    assert_eq!(TALK_AFTER_LISTEN_MS, 10_000);
    assert_eq!(TALK_FADE_IN_MS, 800);
    assert_eq!(TALK_HEARD_MIN_DB, 6.0);
}

#[test]
fn the_vocabulary_round_trips_through_json() {
    let states = [
        TalkState::Requesting,
        TalkState::Talking { until_ms: 5 },
        TalkState::Ended {
            reason: TalkEndReason::NoAnswer,
        },
        TalkState::Denied {
            reason: Some(TalkDenyReason::Budget { retry_in_ms: 3 }),
        },
        TalkState::Denied { reason: None },
    ];
    for s in states {
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(
            serde_json::from_str::<TalkState>(&json).unwrap(),
            s,
            "{json}"
        );
    }
}

#[test]
fn the_wire_shape_of_the_state_and_the_level() {
    assert_eq!(
        serde_json::to_string(&TalkState::Talking { until_ms: 5 }).unwrap(),
        r#"{"state":"talking","until_ms":5}"#
    );
    assert_eq!(serde_json::to_string(&TalkLevel::new(70)).unwrap(), "70");
    assert_eq!(serde_json::from_str::<TalkLevel>("30").unwrap().pct, 30);
}

#[test]
fn talk_levels_snap_to_the_step_grid_between_10_and_70() {
    let snap = |p| TalkLevel::new(p).pct;
    assert_eq!(snap(0), 10);
    assert_eq!(snap(14), 10);
    assert_eq!(snap(15), 20);
    assert_eq!(snap(50), 50);
    assert_eq!(snap(64), 60);
    assert_eq!(snap(65), 70);
    assert_eq!(snap(100), 70);
    assert_eq!(snap(255), 70);
    assert_eq!(TalkLevel::default().pct, 50);
    for p in 0..=255u8 {
        let v = snap(p);
        assert!((10..=70).contains(&v) && v % 10 == 0, "{p} -> {v}");
    }
}
