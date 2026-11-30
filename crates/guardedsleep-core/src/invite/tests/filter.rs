//! The "only local" filter of the project relay.

use super::common::*;
use crate::invite::filter_only_local;

#[test]
fn filter_only_local_removes_exactly_the_project_relay_entries() {
    let set = vec![
        relay("GS.Project.test/signaling"),
        relay("gs.project.test.evil.example"),
        lan("192.168.1.5:8787"),
        relay("own.test:8443/x"),
    ];
    let kept = filter_only_local(&set, Some("gs.project.test"));
    let urls: Vec<&str> = kept.iter().map(|m| m.url.as_str()).collect();
    assert_eq!(
        urls,
        [
            "wss://gs.project.test.evil.example",
            "ws://192.168.1.5:8787",
            "wss://own.test:8443/x"
        ]
    );
}

#[test]
fn without_a_project_host_the_set_is_unchanged() {
    let set = vec![relay("gs.project.test"), lan("192.168.1.5:8787")];
    assert_eq!(filter_only_local(&set, None), set);
    assert_eq!(filter_only_local(&set, Some("")), set);
}
