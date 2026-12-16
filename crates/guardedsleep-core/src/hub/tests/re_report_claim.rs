//! A re-report and another parent's claim (`alarm-on-intermittent-crying`, slice 4): a short
//! re-report keeps the silenced parent calm, a full alarm rings it. Two trusted parents, threshold
//! 0.01, hold 5 s, window 30 s; times are ms into the scenario ("T"), the baby samples every 100 ms.
// aihealth: disable=primitive_obsession -- the helpers take clock readings and event numbers in ms and plain integers, like the fake-clock tests they serve

use super::super::test_support::*;
use super::super::*;

/// The scenario clock starts here, after the hub's own set-up.
const BASE: u64 = 2_000;

/// A parent acknowledges at this T; the first cry (0 to 8 s) opened both gates at 4.9 s.
const CLAIM_AT: u64 = 8_000;

/// One `noise_alert` a parent got: T, event number, whether it carries the re-report marker.
#[derive(Debug, PartialEq)]
struct Got {
    at: u64,
    seq: u32,
    reopen: bool,
}

fn got(at: u64, seq: u32, reopen: bool) -> Got {
    Got { at, seq, reopen }
}

fn hub_of_two() -> BabyHub {
    let mut hub = started_hub(2);
    for i in 0..2 {
        pin(&mut hub, id(i));
        trust(&mut hub, id(i));
    }
    tick(&mut hub, 1_000);
    hub.handle(
        1_000,
        HubInput::Shared {
            input: crate::link::LinkInput::SetNoiseGate {
                threshold: 0.01,
                hold_ms: 5_000,
                window_ms: Some(30_000),
            },
        },
    );
    hub
}

fn alerts_for(actions: &[HubAction], link: LinkId, at: u64) -> Vec<Got> {
    sent(actions, link)
        .into_iter()
        .filter_map(|m| match m {
            DataMessage::NoiseAlert { event, reopen, .. } => Some(Got {
                at,
                seq: event?.seq,
                reopen: reopen == Some(true),
            }),
            _ => None,
        })
        .collect()
}

/// A cry from 0 to 8 s opens both gates at 4.9 s, parent A (link 0) acknowledges at 8 s, and then
/// `then` (loud ranges, ms) sounds until `until`. Returns what A and B got.
fn after_a_claim(then: &[(u64, u64)], until: u64) -> (Vec<Got>, Vec<Got>) {
    let mut hub = hub_of_two();
    let (mut a, mut b) = (Vec::new(), Vec::new());
    let loud: Vec<(u64, u64)> = std::iter::once((0, 8_000))
        .chain(then.iter().copied())
        .collect();
    for t in (0..=until).step_by(100) {
        let now = BASE + t;
        let is_loud = loud.iter().any(|&(s, e)| (s..e).contains(&t));
        let rms = if is_loud { 0.9 } else { 0.001 };
        let mut actions = hub.handle(now, HubInput::AudioLevel { rms });
        actions.extend(tick(&mut hub, now));
        if t == CLAIM_AT {
            let ack = ClaimAck {
                event: hub.gates[0].event().expect("A's gate opened"),
                current: true,
            };
            hub.on_claim(id(0), ack, now, &mut actions);
        }
        a.extend(alerts_for(&actions, id(0), t));
        b.extend(alerts_for(&actions, id(1), t));
    }
    (a, b)
}

// spec: audio-monitoring/re-report-keeps-the-claim-calm
#[test]
fn a_re_report_after_a_claim_reaches_the_claimer_and_not_the_silenced_parent() {
    let (a, b) = after_a_claim(&[(50_000, 51_200)], 80_000);
    assert_eq!(a, vec![got(4_900, 1, false), got(50_900, 1, true)]);
    assert_eq!(b, vec![got(4_900, 1, false)]);
}

// spec: audio-monitoring/sustained-cry-after-an-alert-rings-the-silenced-parent
#[test]
fn a_sustained_cry_after_a_claim_is_calm_at_50_9_s_and_rings_the_silenced_parent_at_54_9_s() {
    let (a, b) = after_a_claim(&[(50_000, 56_000)], 80_000);
    assert_eq!(
        a,
        vec![
            got(4_900, 1, false),
            got(50_900, 1, true),
            got(54_900, 2, false)
        ]
    );
    assert_eq!(b, vec![got(4_900, 1, false), got(54_900, 2, false)]);
}

// spec: audio-monitoring/sustained-cry-after-an-alert-rings-the-silenced-parent
#[test]
fn a_cry_of_4_5_s_after_a_claim_never_rings_the_silenced_parent() {
    let (a, b) = after_a_claim(&[(50_000, 54_500)], 80_000);
    assert_eq!(a, vec![got(4_900, 1, false), got(50_900, 1, true)]);
    assert_eq!(b, vec![got(4_900, 1, false)]);
}
