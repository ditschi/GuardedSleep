//! `baby-hub-five-parents`, slice "five links, two places": each `five-parents-*` scenario runs as
//! its own test (so a red one names itself), plus two inline scenarios for the places rule.

use guardedsleep_sim::rng::Seed;
use guardedsleep_sim::scenario::Scenario;
use guardedsleep_sim::{Verdict, load_scenarios, run_scenario};

fn run(sc: &Scenario) {
    for n in 1..=5 {
        let res = run_scenario(sc, Seed(n), false).map_or_else(
            |e| panic!("{}: a hub with five links builds (cap 5): {e}", sc.id),
            |r| r,
        );
        assert!(
            matches!(res.verdict(sc), Verdict::Pass),
            "{} seed {n}:\n{}",
            sc.id,
            res.report()
        );
    }
}

fn committed(id: &str) -> Scenario {
    load_scenarios()
        .expect("scenarios load")
        .into_iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("scenario {id} exists"))
}

macro_rules! committed_scenario {
    ($name:ident, $id:literal) => {
        #[test]
        fn $name() {
            run(&committed($id));
        }
    };
}

committed_scenario!(grandma_alone, "five-parents-grandma-alone");
committed_scenario!(mum_and_dad_connect, "five-parents-mum-and-dad-connect");
committed_scenario!(
    one_parents_phone_leaves,
    "five-parents-one-parents-phone-leaves"
);
committed_scenario!(
    back_within_the_grace_period,
    "five-parents-back-within-the-grace-period"
);
committed_scenario!(
    grace_keeps_dads_place,
    "five-parents-grace-keeps-dads-place"
);
committed_scenario!(
    nobody_listening_first_one_wins,
    "five-parents-nobody-listening-first-one-wins"
);

fn five_babies_and_parents(parents: &str, timeline_and_asserts: &str) -> Scenario {
    let babies: Vec<String> = "ABCDE"
        .chars()
        .map(|n| {
            format!(
                r#"{{"id":"baby-{l}","role":"baby","psk":"{n}","hub":"H"}}"#,
                l = n.to_ascii_lowercase()
            )
        })
        .collect();
    let ps: Vec<String> = parents
        .chars()
        .map(|n| {
            format!(
                r#"{{"id":"parent-{l}","role":"parent","psk":"{n}"}}"#,
                l = n.to_ascii_lowercase()
            )
        })
        .collect();
    let json = format!(
        r#"{{"schema":"gs-scenario/1","id":"inline","description":"inline","seed":1,
        "peers":[{},{}],{timeline_and_asserts}}}"#,
        babies.join(","),
        ps.join(",")
    );
    Scenario::parse(&json).expect("inline scenario parses")
}

// spec: link-supervision/nobody-listening-first-one-wins-failure-guard
#[test]
fn three_links_proven_in_one_pass_never_yield_three_trusted() {
    let sc = five_babies_and_parents(
        "ABC",
        r#""timeline":[{"at":0,"do":"start"},{"at":200000,"do":"end"}],
        "assert":[
          {"peer":"baby-a","never":"hub_status","where":{"status":{"connected":3}}},
          {"peer":"baby-a","event":"hub_status","where":{"status":{"connected":2}},"count_min":1}
        ]"#,
    );
    run(&sc);
}

// spec: link-supervision/nobody-listening-first-one-wins-failure-guard
#[test]
fn a_refused_link_never_gets_talk_rights() {
    let sc = five_babies_and_parents(
        "ABC",
        r#""timeline":[{"at":0,"do":"start"},
          {"at":0,"do":"network_down","peer":"parent-c"},
          {"at":30000,"do":"network_up","peer":"parent-c"},
          {"at":60000,"do":"input","peer":"parent-c","input":{"type":"set_talk","pressed":true}},
          {"at":63000,"do":"input","peer":"parent-c","input":{"type":"set_talk","pressed":false}},
          {"at":100000,"do":"end"}],
        "assert":[
          {"peer":"parent-c","never":"talk_changed","where":{"state":{"state":"talking"}}},
          {"peer":"baby-a","event":"hub_status","where":{"status":{"connected":2}},"count_min":1}
        ]"#,
    );
    run(&sc);
}
