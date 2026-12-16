use super::super::test_support::*;
use super::super::*;
use crate::link::CLAIM_TTL_MS;
use crate::noise::GateChange;
use crate::protocol::NoiseEventRef;
use std::collections::BTreeMap;

const EVENT: NoiseEventRef = NoiseEventRef { nonce: 3, seq: 1 };

fn claim(claimer: u8, since: u64) -> Claim {
    Claim {
        event: EVENT,
        claimer: id(claimer),
        since,
        span: true,
        told: BTreeMap::new(),
    }
}

/// Link 1's gate change under link 0's claim at 1 s, and what the hub then holds as muted.
fn muted_after(change: GateChange) -> (GateOutcome, Option<NoiseEventRef>) {
    let mut hub = two_trusted_hub();
    hub.claim = Some(claim(0, 1_000));
    let outcome = GateOutcome {
        rms: 0.5,
        loud: true,
        change: Some(change),
        event: Some(NoiseEventRef { nonce: 3, seq: 9 }),
    };
    (
        hub.mute_under_claim(id(1), outcome, At(1_500)),
        hub.muted[1],
    )
}

// spec: audio-monitoring/a-gate-opens-after-the-acknowledgement
#[test]
fn a_full_alarm_held_back_under_a_claim_records_its_event_as_muted() {
    let (outcome, muted) = muted_after(GateChange::Loud { rms: 0.5 });
    assert!(outcome.change.is_none());
    assert_eq!(muted, Some(NoiseEventRef { nonce: 3, seq: 9 }));
}

// spec: audio-monitoring/a-gate-opens-after-the-acknowledgement
#[test]
fn a_re_report_held_back_under_a_claim_records_no_muted_event() {
    let (outcome, muted) = muted_after(GateChange::ReReport { rms: 0.5 });
    assert!(outcome.change.is_none());
    assert_eq!(muted, None);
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
    assert_eq!(
        told,
        BTreeMap::from([(id(1), hub.gates[1].event().expect("opened"))])
    );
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

/// Link 1 is told of a claim by link 0 and then loses its connection; the claim runs out.
fn claim_lapses_while_told_link_is_down() -> (BabyHub, u64) {
    let mut hub = two_trusted_hub();
    let now = open_both_gates(&mut hub);
    let ack = ack_of(&hub, 0);
    hub.on_claim(id(0), ack, now, &mut Vec::new());
    lose(&mut hub, id(1));
    let end = now + CLAIM_TTL_MS;
    let actions = tick(&mut hub, end);
    assert!(hub.claim.is_none(), "the claim ran out");
    assert!(sent(&actions, id(1)).is_empty(), "link 1 is not open");
    (hub, end)
}

#[test]
fn a_told_link_that_rejoins_after_the_claim_ran_out_hears_that_it_ended() {
    let (mut hub, end) = claim_lapses_while_told_link_is_down();
    let event = hub.gates[1].event().expect("opened");
    trust(&mut hub, id(1));
    let actions = tick(&mut hub, end + 1_000);
    assert!(
        sent(&actions, id(1)).contains(&DataMessage::NoiseClaimEnded { event }),
        "{:?}",
        sent(&actions, id(1))
    );
    let again = tick(&mut hub, end + 2_000);
    assert!(
        !sent(&again, id(1)).contains(&DataMessage::NoiseClaimEnded { event }),
        "told once"
    );
}

#[test]
fn a_link_released_loses_its_muted_event() {
    let mut hub = two_trusted_hub();
    hub.muted[1] = Some(EVENT);
    hub.release_link(id(1), None, 2_000, &mut Vec::new());
    assert_eq!(hub.muted[1], None);
}

#[test]
fn a_link_that_starts_again_loses_its_muted_event() {
    let mut hub = two_trusted_hub();
    hub.muted[1] = Some(EVENT);
    hub.run_step(Step::Reopen(id(1)), 2_000, &mut Vec::new());
    assert_eq!(hub.muted[1], None);
}

#[test]
fn a_forgotten_link_loses_its_muted_event() {
    let mut hub = started_hub(2);
    trust(&mut hub, id(0));
    hub.muted[1] = Some(EVENT);
    hub.handle(1_000, HubInput::ForgetLink { link: id(1) });
    assert_eq!(hub.muted[1], None);
}

#[test]
fn a_second_claim_for_the_event_already_claimed_changes_nothing() {
    let mut hub = two_trusted_hub();
    let now = open_both_gates(&mut hub);
    let ack = ack_of(&hub, 0);
    hub.on_claim(id(0), ack, now, &mut Vec::new());
    hub.on_claim(id(0), ack, now + 1_000, &mut Vec::new());
    let claim = hub.claim.as_ref().expect("still claimed");
    assert_eq!(claim.since, now);
    assert_eq!(claim.told.len(), 1, "the told links are kept");
}

#[test]
fn the_other_parent_claiming_the_same_event_takes_the_claim_over() {
    let mut hub = two_trusted_hub();
    let now = open_both_gates(&mut hub);
    hub.on_claim(id(0), ack_of(&hub, 0), now, &mut Vec::new());
    let same_event = ClaimAck {
        event: hub.claim.as_ref().expect("claimed").event,
        current: true,
    };
    hub.on_claim(id(1), same_event, now + 1_000, &mut Vec::new());
    let claim = hub.claim.as_ref().expect("claimed");
    assert_eq!((claim.claimer, claim.since), (id(1), now + 1_000));
}

fn claim_result(out: &[HubAction], link: u8) -> Option<(bool, bool)> {
    sent(out, id(link)).into_iter().find_map(|m| match m {
        DataMessage::NoiseAckResult {
            delivered,
            nobody_else,
            ..
        } => Some((delivered, nobody_else)),
        _ => None,
    })
}

#[test]
fn the_claimer_hears_whether_another_parent_was_told() {
    let mut hub = two_trusted_hub();
    let now = open_both_gates(&mut hub);
    let mut out = Vec::new();
    hub.on_claim(id(0), ack_of(&hub, 0), now, &mut out);
    assert_eq!(claim_result(&out, 0), Some((true, false)));
}

#[test]
fn a_claim_only_the_claimer_can_hear_is_kept_for_later_or_dropped_when_not_current() {
    for (current, result, stored) in [(true, (false, true), true), (false, (false, false), false)] {
        let mut hub = two_trusted_hub();
        let mut out = Vec::new();
        let ack = ClaimAck {
            event: EVENT,
            current,
        };
        hub.on_claim(id(0), ack, 1_000, &mut out);
        assert_eq!(claim_result(&out, 0), Some(result), "current: {current}");
        assert_eq!(hub.claim.is_some(), stored, "current: {current}");
    }
}

#[test]
fn a_claims_sound_span_ends_when_every_gate_is_closed() {
    let mut hub = two_trusted_hub();
    let now = open_both_gates(&mut hub);
    hub.on_claim(id(0), ack_of(&hub, 0), now, &mut Vec::new());
    assert!(hub.claim.as_ref().is_some_and(|c| c.span));
    let mut t = now;
    for _ in 0..60 {
        t += 100;
        hub.handle(t, HubInput::AudioLevel { rms: 0.001 });
    }
    assert!(!hub.gates.iter().any(LinkGate::is_loud));
    assert!(hub.claim.as_ref().is_some_and(|c| !c.span));
}
