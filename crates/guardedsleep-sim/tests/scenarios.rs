//! Runs every committed scenario with 20 seeds, checks that scenarios marked `expected_fail`
//! still fail, lints the committed traces and checks determinism.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use guardedsleep_sim::lint::lint_trace;
use guardedsleep_sim::rng::Seed;
use guardedsleep_sim::scenario::Scenario;
use guardedsleep_sim::trace::TraceOrigin;
use guardedsleep_sim::world::World;
use guardedsleep_sim::{
    Verdict, load_scenarios, run_scenario, run_scenario_with_canary, traces_dir,
};

const SEEDS: u64 = 20;

#[test]
fn all_scenarios_pass_with_every_seed() {
    let scenarios = load_scenarios().expect("scenarios load");
    assert!(scenarios.len() >= 25, "scenario set shrank");
    // Runs are independent and the suite is the slowest test: spread the matrix over several cores.
    let jobs: Vec<(usize, u64)> = scenarios
        .iter()
        .enumerate()
        .flat_map(|(i, sc)| (1..=sc.max_seeds.map_or(SEEDS, |m| m.min(SEEDS))).map(move |n| (i, n)))
        .collect();
    let mut found = run_in_parallel(&jobs, |&(i, n)| seed_problem(&scenarios[i], n));
    // Stable output: scenario order, then seed.
    found.sort_by_key(|((i, n), _)| (*i, *n));
    let problems: Vec<String> = found.into_iter().map(|(_, p)| p).collect();
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// What is wrong with one scenario run under one seed, if anything. The log canary rides along: a
/// secret in anything a platform could log is a violation.
fn seed_problem(sc: &Scenario, n: u64) -> Option<String> {
    let seed = Seed(n);
    let res = match run_scenario_with_canary(sc, seed) {
        Err(e) => {
            return Some(format!(
                "{} seed {seed}: scenario does not build: {e}",
                sc.id
            ));
        }
        Ok(res) => res,
    };
    match res.verdict(sc) {
        Verdict::Pass | Verdict::ExpectedFail => None,
        Verdict::UnexpectedPass => Some(format!(
            "{} seed {seed}: passes but is marked expected_fail; remove the marker",
            sc.id
        )),
        Verdict::Fail => Some(format!("{} seed {seed}:\n{}", sc.id, res.report())),
    }
}

/// Half the cores by default: nextest runs other test binaries beside this one, and a running
/// emulator gate on the same machine must not starve (AGENTS.md §10.1). GS_SIM_THREADS overrides.
fn sim_workers() -> usize {
    std::env::var("GS_SIM_THREADS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()) / 2)
        .max(1)
}

/// Runs `check` on every job on `sim_workers()` threads and returns the jobs that reported
/// something, in no particular order. A shared index instead of static chunks, so a few long
/// scenarios do not unbalance the workers.
fn run_in_parallel<J: Copy + Sync + Send>(
    jobs: &[J],
    check: impl Fn(&J) -> Option<String> + Sync,
) -> Vec<(J, String)> {
    let next = AtomicUsize::new(0);
    let found = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..sim_workers() {
            scope.spawn(|| {
                while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if let Some(p) = check(job) {
                        found.lock().unwrap().push((*job, p));
                    }
                }
            });
        }
    });
    found.into_inner().unwrap()
}

#[test]
fn a_seed_fully_determines_the_run() {
    let sc = load_scenarios()
        .unwrap()
        .into_iter()
        .find(|s| s.id == "wifi-baby-90s")
        .unwrap();
    let a = run_scenario(&sc, Seed(7), true).unwrap();
    let b = run_scenario(&sc, Seed(7), true).unwrap();
    let origin = TraceOrigin {
        id: "t",
        seed: Seed(7),
        scenario: "s",
    };
    assert_eq!(a.world.recs.len(), b.world.recs.len());
    for (x, y) in a.world.recs.iter().zip(&b.world.recs) {
        assert_eq!(x.to_json(&origin), y.to_json(&origin));
    }
}

#[test]
fn committed_traces_pass_the_shareable_lint() {
    let mut n = 0;
    for entry in std::fs::read_dir(traces_dir()).unwrap().flatten() {
        let p = entry.path();
        if p.extension().is_some_and(|x| x == "json") {
            let errs = lint_trace(&std::fs::read_to_string(&p).unwrap());
            assert!(errs.is_empty(), "{}: {errs:?}", p.display());
            n += 1;
        }
    }
    assert!(n >= 8);
}

#[test]
fn recorded_traces_of_every_exported_scenario_are_lint_clean() {
    for sc in load_scenarios().unwrap() {
        if sc.export_traces.is_empty() {
            continue;
        }
        let res = run_scenario(&sc, sc.seed, true).unwrap();
        for rec in &res.world.recs {
            let errs = lint_trace(&rec.to_json(&TraceOrigin {
                id: "x",
                seed: sc.seed,
                scenario: &sc.id,
            }));
            assert!(errs.is_empty(), "{} {}: {errs:?}", sc.id, rec.actor);
        }
    }
}

/// A world with the log canary on that has run to its end without a violation.
fn canary_world_after_run(sc: &Scenario) -> World {
    let mut world = World::new(sc, Seed(1), false).unwrap();
    world.enable_log_canary();
    world.run();
    assert!(world.violations.is_empty(), "{:?}", world.violations);
    world
}

fn scenario(id: &str) -> Scenario {
    load_scenarios()
        .unwrap()
        .into_iter()
        .find(|s| s.id == id)
        .unwrap()
}

#[test]
fn the_canary_list_of_a_run_has_the_run_time_parent_secret() {
    let res = run_scenario_with_canary(&scenario("happy-path"), Seed(1)).unwrap();
    assert!(res.clean(), "{}", res.report());
    assert!(res.world.canary_lines() > 10, "the canary scanned nothing");
    let secret = res
        .world
        .canary_parent_secret()
        .expect("the first pairing draws a parent secret");
    assert_eq!(secret.len(), 32);
    let set = res.world.canary_set().unwrap();
    for name in [
        "psk",
        "envelope_key",
        "admission_key",
        "room_id",
        "invite",
        "parent_secret",
        "parent_subkey_parent_tag",
        "parent_subkey_baby_tag",
        "parent_subkey_parent_proof",
        "parent_subkey_baby_proof",
        "parent_pin_message",
        "plaintext_sdp",
    ] {
        assert!(set.has(name), "canary `{name}` missing from a pairing run");
    }
    assert!(set.names().iter().any(|n| n.starts_with("seed_")));
    set.self_check().expect("scanner self check");
}

/// The inviter's own pairing secrets are canaries of an invite run: mum's PSK and her parent
/// secret may never reach a log, in any encoding, while she invites a second parent device. The
/// run is scanned by `run_scenario_with_canary`; this pins that the secrets were on the list.
// spec: pairing/inviter-s-secrets-stay-out-attack
#[test]
fn the_inviters_secrets_are_canaries_of_an_invite_run() {
    for id in [
        "parent-invites-a-parent-device",
        "inviter-declines-after-a-minute",
    ] {
        let res = run_scenario_with_canary(&scenario(id), Seed(1)).unwrap();
        assert!(res.clean(), "{id}: {}", res.report());
        assert!(res.world.canary_lines() > 10, "the canary scanned nothing");
        let set = res.world.canary_set().unwrap();
        for name in ["psk", "parent_secret", "invite", "room_id", "psk_other"] {
            assert!(
                set.has(name),
                "{id}: canary `{name}` missing from an invite run"
            );
        }
    }
}

/// The baby device name is a canary of the run; it may travel only inside the DataChannel.
// spec: pairing/baby-device-name-never-leaves-the-channel-failure-guard
#[test]
fn the_baby_device_name_is_a_canary_of_the_run() {
    let world = canary_world_after_run(&scenario("baby-name-stays-in-channel"));
    let set = world.canary_set().unwrap();
    assert!(set.has("baby_device_name_baby"), "{:?}", set.names());
    set.self_check().expect("scanner self check");
}

/// A planted leak goes through the same path as the core's own output and fails the run, whatever
/// the encoding; the message names the canary and never the value.
#[test]
fn a_planted_leak_fails_the_run_and_the_message_hides_the_value() {
    use base64::Engine;
    let sc = scenario("happy-path");
    let clean = run_scenario_with_canary(&sc, Seed(1)).unwrap();
    let psk = guardedsleep_sim::world::synthetic_psk("A");
    let secret = clean.world.canary_parent_secret().unwrap().to_vec();
    let b64url = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let planted: Vec<(&str, String)> = vec![
        ("psk", b64url.encode(&psk)),
        ("psk", psk.iter().map(|b| format!("{b:02x}")).collect()),
        (
            "parent_secret",
            secret.iter().map(|b| format!("{b:02X}")).collect(),
        ),
        (
            "parent_secret",
            base64::engine::general_purpose::STANDARD.encode(&secret),
        ),
        (
            "plaintext_sdp",
            "offer v=0\r\no=- 1 2 IN IP4 0.0.0.0".to_owned(),
        ),
    ];
    // One world for every plant: the run-time parent secret is known after the run, and each
    // plant is a distinct (canary, encoding, kind) so none hides behind another.
    let mut world = canary_world_after_run(&sc);
    for (n, (name, text)) in planted.into_iter().enumerate() {
        let before = world.violations.len();
        world.log_line(
            0,
            &format!("planted{n}"),
            &format!("INFO value={text}"),
            false,
        );
        let new = &world.violations[before..];
        let violation = new
            .iter()
            .find(|v| v.contains(&format!("canary: {name} ")))
            .unwrap_or_else(|| panic!("planted `{name}` leak not caught: {new:?}"));
        assert!(!violation.contains(&text), "the violation prints the value");
    }
}

#[test]
fn a_leak_in_a_wire_payload_is_caught_for_secrets_but_not_for_room_ids() {
    let sc = scenario("happy-path");
    let mut world = World::new(&sc, Seed(1), false).unwrap();
    world.enable_log_canary();
    let room =
        guardedsleep_core::pairing::derive_room_id(&guardedsleep_sim::world::synthetic_psk("A"));
    world.log_line(0, "wire", &format!("{{\"room\":\"{room}\"}}"), true);
    assert!(world.violations.is_empty(), "{:?}", world.violations);
    world.log_line(0, "wire", &format!("{{\"room\":\"{room}\"}}"), false);
    assert!(!world.violations.is_empty());
}

#[test]
fn issued_turn_credentials_are_canaries_and_the_wire_exemption_does_not_cover_them() {
    let sc = scenario("turn-credentials-renewed-across-a-long-outage");
    let res = run_scenario_with_canary(&sc, Seed(1)).unwrap();
    assert!(res.clean(), "{}", res.report());
    let set = res.world.canary_set().unwrap();
    assert!(
        set.has("turn_password") && set.has("turn_password_1"),
        "{:?}",
        set.names()
    );
    // What an unredacted Debug of the frame would print, as wire text and as log text.
    let mut world = canary_world_after_run(&sc);
    let leak = r#"MailboxFrame { id: 0, bytes: "{\"type\":\"ice_servers\",\"credential\":\"simcred1\"}" }"#;
    world.log_line(0, "planted", leak, true);
    assert!(
        world
            .violations
            .iter()
            .any(|v| v.contains("canary: turn_password ")),
        "{:?}",
        world.violations
    );
}

/// The run learns the frame values of the platform's answer from the input it logs, before the
/// line is scanned, so a leak of them anywhere later is a violation.
// spec: parent-alerts/level-never-leaves-the-device-failure
#[test]
fn the_ambient_frames_of_a_run_are_canaries() {
    let world = canary_world_after_run(&scenario("adaptive-start-volume-never-leaves-the-device"));
    let set = world.canary_set().unwrap();
    assert!(
        set.has("ambient_text_0.083711") && set.has("ambient_bytes_0.083711"),
        "{:?}",
        set.names()
    );
}

/// The scenario assertions have no numeric bound on an event field, so the `down_ms` limit of the
/// path switch is checked on the run itself. With the 15 s liveness the link usually recovers
/// before escalation level 1 (20 s), and `link_restored` is only reported after level 1: at most
/// one event, and when there is one its `down_ms` is below the limit.
// spec: link-supervision/wi-fi-to-mobile-data
#[test]
fn a_path_switch_is_restored_with_down_ms_below_30_seconds() {
    for id in ["path-switch-parent", "path-switch-baby"] {
        let sc = scenario(id);
        for n in 1..=SEEDS {
            let res = run_scenario(&sc, Seed(n), false).unwrap();
            for actor in &res.world.actors {
                let downs: Vec<u64> = actor
                    .events
                    .iter()
                    .filter(|e| e.ev["type"] == "link_restored")
                    .map(|e| {
                        e.ev["down_ms"]
                            .as_u64()
                            .expect("link_restored carries down_ms")
                    })
                    .collect();
                assert!(downs.len() <= 1, "{id} seed {n} {}: {downs:?}", actor.name);
                assert!(
                    downs.iter().all(|d| *d < 30_000),
                    "{id} seed {n} {}: {downs:?}",
                    actor.name
                );
            }
        }
    }
}
