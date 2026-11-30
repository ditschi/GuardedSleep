use super::*;

#[test]
fn a_good_list_passes() {
    assert_eq!(validate(&good(), today()), Report::default());
}

#[test]
fn an_empty_stun_list_fails() {
    let mut l = good();
    l.stun.clear();
    let r = validate(&l, today());
    assert!(
        r.errors.iter().any(|e| e.contains("STUN list is empty")),
        "{r:?}"
    );
}

#[test]
fn one_stun_server_is_enough_since_the_third_party_entries_went() {
    let mut l = good();
    l.stun = vec![Stun {
        host: "gs.example.net".into(),
        operator: "Project".into(),
        ..stun()
    }];
    assert_eq!(validate(&l, today()), Report::default());
}

#[test]
fn a_pending_project_server_may_lack_its_policy_links() {
    assert_eq!(validate(&good(), today()), Report::default());
}

#[test]
fn a_live_project_server_needs_https_policy_and_imprint() {
    let mut l = good();
    l.project.status = ProjectStatus::Live;
    let r = validate(&l, today());
    assert_eq!(r.errors.len(), 2, "{r:?}");
    l.project.privacy_policy = Some("https://gs.example.net/privacy".into());
    l.project.imprint = Some("http://gs.example.net/imprint".into());
    let r = validate(&l, today());
    assert!(r.errors.iter().any(|e| e.contains("imprint")), "{r:?}");
    l.project.imprint = Some("https://gs.example.net/imprint".into());
    assert_eq!(validate(&l, today()), Report::default());
}

#[test]
fn project_server_entry_rules() {
    type Mutation = Box<dyn Fn(&mut ProjectServer)>;
    let cases: Vec<(&str, Mutation)> = vec![
        ("host", Box::new(|p| p.host = "wss://x.example.net".into())),
        ("path", Box::new(|p| p.path = "signaling".into())),
        ("path", Box::new(|p| p.path = "/a b".into())),
        ("country", Box::new(|p| p.country = "US".into())),
        ("hoster", Box::new(|p| p.hoster = "a\"b".into())),
        (
            "privacy_policy",
            Box::new(|p| p.privacy_policy = Some("http://x.example/p".into())),
        ),
        ("future", Box::new(|p| p.last_vetted = "2026-11-01".into())),
    ];
    for (needle, mutate) in cases {
        let mut l = good();
        mutate(&mut l.project);
        let r = validate(&l, today());
        assert!(
            r.errors.iter().any(|e| e.contains(needle)),
            "{needle}: {r:?}"
        );
    }
}

#[test]
fn entry_rules() {
    type Mutation = Box<dyn Fn(&mut Lists)>;
    let cases: Vec<(&str, Mutation)> = vec![
        (
            "host",
            Box::new(|l| l.stun[0].host = "wss://x.example.net".into()),
        ),
        (
            "host",
            Box::new(|l| l.stun[0].host = "Stun.Example.net".into()),
        ),
        ("host", Box::new(|l| l.stun[0].host = "10.0.0.1".into())),
        ("host", Box::new(|l| l.stun[0].host = "localhost".into())),
        ("country", Box::new(|l| l.stun[0].country = "US".into())),
        ("country", Box::new(|l| l.stun[0].country = "GB".into())),
        (
            "privacy_policy",
            Box::new(|l| l.stun[0].privacy_policy = Some("http://x.example/p".into())),
        ),
        (
            "last_vetted",
            Box::new(|l| l.stun[0].last_vetted = "2026-13-01".into()),
        ),
        (
            "future",
            Box::new(|l| l.stun[0].last_vetted = "2026-11-01".into()),
        ),
        ("port", Box::new(|l| l.stun[0].port = 0)),
        (
            "listed twice",
            Box::new(|l| l.stun[1].port = l.stun[0].port),
        ),
        ("operator", Box::new(|l| l.stun[0].operator = "a\"b".into())),
    ];
    for (needle, mutate) in cases {
        let mut l = good();
        mutate(&mut l);
        let r = validate(&l, today());
        assert!(
            r.errors.iter().any(|e| e.contains(needle)),
            "{needle}: {r:?}"
        );
    }
}

#[test]
fn a_stale_entry_warns_but_does_not_fail() {
    let mut l = good();
    l.stun[1].last_vetted = "2025-10-24".into();
    l.stun[0].last_vetted = "2024-01-01".into();
    let r = validate(&l, today());
    assert_eq!(r.errors, Vec::<String>::new());
    assert_eq!(r.warnings.len(), 2, "{r:?}");
    // Exactly twelve months is still fresh.
    l.stun[1].last_vetted = "2025-10-25".into();
    l.stun[0].last_vetted = "2025-10-25".into();
    assert_eq!(validate(&l, today()).warnings, Vec::<String>::new());
}
