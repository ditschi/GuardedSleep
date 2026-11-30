use std::path::Path;

use super::*;

#[test]
fn the_shipped_files_pass_the_build_check() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let lists = Lists::load(&dir).unwrap();
    let report = validate(&lists, Date::parse("2026-11-06").unwrap());
    assert_eq!(report.errors, Vec::<String>::new());
    let hosts: Vec<&str> = lists.active_stun().map(|s| s.host.as_str()).collect();
    assert_eq!(
        hosts,
        ["gs.mydata.rocks"],
        "the allowlist is the project host only"
    );
    assert_eq!(lists.project.host, "gs.mydata.rocks");
    assert_eq!(lists.project.mailbox(), "r:gs.mydata.rocks/signaling");
}

#[test]
fn a_project_file_with_a_misspelled_field_is_refused() {
    let stun = r#"{"servers":[]}"#;
    let bad = r#"{"host":"a.b","extra":1}"#;
    assert!(Lists::parse(stun, bad).is_err());
}

#[test]
fn unknown_fields_are_refused() {
    let bad = r#"{"servers":[{"host":"a.b","extra":1}]}"#;
    let project = r#"{"host":"a.b"}"#;
    assert!(Lists::parse(bad, project).is_err());
}

#[test]
fn the_default_ice_set_is_every_entry_of_the_first_two_operators() {
    let l = good();
    let urls: Vec<String> = l.default_ice_stun().iter().map(|s| s.url()).collect();
    assert_eq!(
        urls,
        [
            "stun:a.example.net:3478",
            "stun:a.example.net:443",
            "stun:b.example.net:3478"
        ]
    );
}
