use super::super::test_support::*;
use super::super::*;
use crate::link::CLAIM_TTL_MS;
use crate::protocol::NoiseEventRef;

const EVENT: NoiseEventRef = NoiseEventRef { nonce: 3, seq: 1 };

fn claim(claimer: u8, since: u64) -> Claim {
    Claim {
        event: EVENT,
        claimer: id(claimer),
        since,
        span: true,
        told: Vec::new(),
    }
}

/// Two trusted links; link 0 is the one whose event is `EVENT`.
fn two_trusted_hub() -> BabyHub {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    trust(&mut hub, id(1));
    member_mut(&mut hub, id(0)).current_event_for_test(EVENT);
    hub
}

#[test]
fn a_trusted_link_is_open_and_a_waiting_or_forgotten_one_is_not() {
    let mut hub = started_hub(3);
    trust(&mut hub, id(0));
    assert!(hub.is_open(id(0)));
    assert!(!hub.is_open(id(1)));
    assert!(!hub.is_open(id(9)));
}

#[test]
fn a_trusted_link_is_not_forgotten() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    let actions = hub.handle(1_000, HubInput::ForgetLink { link: id(0) });
    assert!(events(&actions).contains(&&HubEvent::ForgetRefused { link: id(0) }));
    assert!(hub.holds_link(id(0)));
}

#[test]
fn a_message_goes_to_the_parent_of_an_open_link_only() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    let mut out = Vec::new();
    hub.send_to(id(0), &DataMessage::QuietRequest, &mut out);
    assert_eq!(of_link(&out, id(0)).len(), out.len());
    assert!(!out.is_empty());
    let mut none = Vec::new();
    hub.send_to(id(1), &DataMessage::QuietRequest, &mut none);
    assert!(none.is_empty());
}

/// Both links hear `ms` of a loud level, so both gates are open.
fn open_both_gates(hub: &mut BabyHub) -> u64 {
    let mut now = 0;
    for _ in 0..30 {
        now += 100;
        hub.handle(now, HubInput::AudioLevel { rms: 0.001 });
    }
    for _ in 0..80 {
        now += 100;
        hub.handle(now, HubInput::AudioLevel { rms: 0.9 });
        tick(hub, now);
    }
    now
}

fn ack_of(hub: &BabyHub, link: u8) -> ClaimAck {
    ClaimAck {
        event: hub.gates[usize::from(link)].event().expect("gate opened"),
        current: true,
    }
}

// spec: audio-monitoring/acknowledging-ends-the-other-s-open-alert
#[test]
fn a_claim_tells_the_other_parent_with_its_own_event_and_answers_the_claimer() {
    let mut hub = two_trusted_hub();
    let now = open_both_gates(&mut hub);
    let ack = ack_of(&hub, 0);
    let mut out = Vec::new();
    hub.on_claim(id(0), ack, now, &mut out);
    assert!(!of_link(&out, id(1)).is_empty(), "the other parent is told");
    assert!(
        !of_link(&out, id(0)).is_empty(),
        "the claimer hears the result"
    );
    let told = hub
        .claim
        .as_ref()
        .map(|c| c.told.clone())
        .unwrap_or_default();
    assert_eq!(told, vec![(id(1), hub.gates[1].event().expect("opened"))]);
}

// spec: audio-monitoring/only-one-parent-s-gate-opened
#[test]
fn a_claim_while_only_the_claimers_gate_is_open_is_kept_for_later_and_tells_nobody() {
    let mut hub = two_trusted_hub();
    let mut now = 0;
    for _ in 0..30 {
        now += 100;
        hub.handle(now, HubInput::AudioLevel { rms: 0.001 });
    }
    hub.gates[0].restart(3);
    let mut out = Vec::new();
    hub.on_claim(
        id(0),
        ClaimAck {
            event: EVENT,
            current: true,
        },
        now,
        &mut out,
    );
    assert!(of_link(&out, id(1)).is_empty());
    assert!(
        !of_link(&out, id(0)).is_empty(),
        "the claimer hears the result"
    );
    let claim = hub.claim.as_ref().expect("the claim is stored");
    assert!(claim.told.is_empty() && claim.span);
}

#[test]
fn a_claim_is_not_over_while_nothing_ended_it() {
    let hub = two_trusted_hub();
    assert!(!hub.claim_is_over(&claim(0, 1_000), At(1_000)));
    assert!(!hub.claim_is_over(&claim(0, 1_000), At(1_000 + CLAIM_TTL_MS - 1)));
}

#[test]
fn a_claim_is_over_when_its_time_ran_out_to_the_millisecond() {
    let hub = two_trusted_hub();
    assert!(hub.claim_is_over(&claim(0, 1_000), At(1_000 + CLAIM_TTL_MS)));
}

#[test]
fn a_claim_is_over_when_the_event_is_a_new_one() {
    let mut hub = two_trusted_hub();
    member_mut(&mut hub, id(0)).current_event_for_test(NoiseEventRef { nonce: 3, seq: 2 });
    assert!(hub.claim_is_over(&claim(0, 1_000), At(2_000)));
}

#[test]
fn a_claim_is_over_when_its_claimer_is_gone() {
    let mut hub = two_trusted_hub();
    lose(&mut hub, id(0));
    assert!(hub.claim_is_over(&claim(0, 1_000), At(2_000)));
}

fn loud_outcome(event: NoiseEventRef) -> GateOutcome {
    GateOutcome {
        rms: 0.5,
        loud: true,
        change: Some(GateChange::Loud { rms: 0.5 }),
        event: Some(event),
    }
}

// spec: audio-monitoring/a-gate-opens-after-the-acknowledgement
#[test]
fn a_gate_opening_under_a_live_claim_raises_no_alert_until_the_last_millisecond() {
    let other = NoiseEventRef { nonce: 3, seq: 9 };
    for (now, muted) in [
        (1_000 + CLAIM_TTL_MS - 1, true),
        (1_000 + CLAIM_TTL_MS, false),
    ] {
        let mut hub = two_trusted_hub();
        hub.claim = Some(claim(0, 1_000));
        let outcome = hub.mute_under_claim(id(1), loud_outcome(other), At(now));
        assert_eq!(outcome.change.is_none(), muted, "at {now}");
        assert!(outcome.loud, "the audio path still follows the gate");
    }
}
