//! `baby-hub-five-parents`, slice "places full" (4.1): each `places-full-*` scenario runs as its
//! own test (so a red one names itself), plus the refusal linger and the log canary over accepted
//! and refused `places_full`.

use guardedsleep_sim::rng::Seed;
use guardedsleep_sim::scenario::Scenario;
use guardedsleep_sim::{Verdict, load_scenarios, run_scenario, run_scenario_with_canary};

/// The longest an attempt may stay in `Phase::Refusing` after it sent the outcome.
const REFUSE_LINGER_MS: u64 = 2_000;

fn committed(id: &str) -> Scenario {
    load_scenarios()
        .expect("scenarios load")
        .into_iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("scenario {id} exists"))
}

fn run(id: &str) {
    let sc = committed(id);
    for n in 1..=3 {
        let res = run_scenario(&sc, Seed(n), false).unwrap_or_else(|e| panic!("{id}: builds: {e}"));
        assert!(
            matches!(res.verdict(&sc), Verdict::Pass),
            "{id} seed {n}:\n{}",
            res.report()
        );
    }
}

// spec: link-supervision/grandma-joins-while-mum-and-dad-listen
// spec: link-supervision/grandma-stays-on-home
// spec: connection-status/grandma-is-told-she-is-not-listening
#[test]
fn grandma_in_a_rejoin_window_is_told_places_full() {
    run("places-full-grandma-in-a-rejoin-window");
}

// spec: link-supervision/new-parent-paired-a-minute-ago-failure
// spec: connection-status/never-looks-monitored-failure
#[test]
fn a_first_pin_parent_is_refused_keeps_the_pin_and_connects_in_a_later_window() {
    run("places-full-first-pin-parent-is-refused-and-connects-later");
}

// spec: link-supervision/stranger-probes-a-full-baby-device-attack
#[test]
fn a_stranger_gets_nothing_from_a_full_baby_device() {
    run("places-full-stranger-gets-nothing");
}

fn count(w: &guardedsleep_sim::world::World, peer: &str, ty: &str) -> usize {
    w.actor_ix(peer).map_or(0, |a| {
        w.actors[a]
            .events
            .iter()
            .filter(|e| e.ev["type"] == ty)
            .count()
    })
}

// spec: link-supervision/new-parent-paired-a-minute-ago-failure
#[test]
fn the_log_canary_stays_silent_over_accepted_and_refused_places_full() {
    for id in [
        "places-full-grandma-in-a-rejoin-window",
        "places-full-first-pin-parent-is-refused-and-connects-later",
    ] {
        let sc = committed(id);
        for n in 1..=3 {
            let res = run_scenario_with_canary(&sc, Seed(n)).expect("scenario builds");
            assert!(
                res.world.violations.is_empty(),
                "{id}: {:?}",
                res.world.violations
            );
            assert!(
                count(&res.world, "baby-c", "refused_places_full") >= 1,
                "{id}: the canary ran over a refusal that happened"
            );
        }
    }
}

// spec: link-supervision/grandma-joins-while-mum-and-dad-listen
#[test]
fn the_refused_attempt_lingers_two_seconds_at_most_and_no_rejoin_reopens_it() {
    // A rejoin every second right after the window opens, inside any linger.
    let text = std::fs::read_to_string(
        guardedsleep_sim::scenarios_dir().join("places-full-grandma-in-a-rejoin-window.json"),
    )
    .expect("scenario file");
    let mut doc: serde_json::Value = serde_json::from_str(&text).expect("json");
    if let Some(steps) = doc["timeline"].as_array_mut() {
        for s in 301..320 {
            steps
                .push(serde_json::json!({"at": s * 1000, "do": "reopen_join", "peer": "parent-a"}));
        }
    }
    let sc = Scenario::parse(&doc.to_string()).expect("variant parses");
    let res = run_scenario(&sc, Seed(1), false).expect("scenario builds");
    let w = &res.world;
    let baby = w.actor_ix("baby-c").expect("baby-c");
    let sent = w.actors[baby]
        .events
        .iter()
        .filter(|e| e.ev["type"] == "refused_places_full")
        .map(|e| e.t)
        .collect::<Vec<_>>();
    assert_eq!(sent.len(), 1, "one refusal, however many rejoins: {sent:?}");
    let closed = w.actors[baby]
        .events
        .iter()
        .filter(|e| e.ev["type"] == "close_attempt" && e.t >= sent[0])
        .map(|e| e.t)
        .next()
        .expect("the refused attempt is closed");
    assert!(
        closed - sent[0] <= REFUSE_LINGER_MS,
        "linger {}",
        closed - sent[0]
    );
    let reopened = w
        .attempts
        .iter()
        .filter(|(a, t)| *a == baby && *t > sent[0] && *t <= closed + REFUSE_LINGER_MS)
        .count();
    assert_eq!(
        reopened, 0,
        "no probe or rejoin reopens the refused attempt"
    );
}
