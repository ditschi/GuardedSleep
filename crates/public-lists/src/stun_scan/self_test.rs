//! The check proves itself before it is trusted.

use super::{Allowlist, SourceFile, scan_text};

/// One self-test case: a text scanned at a path, and what the scan must find.
struct Case<'a> {
    path: &'a str,
    text: &'a str,
    /// The number of findings the scan must report.
    expect: usize,
    failure: &'a str,
}

fn run(case: &Case, allowed: &Allowlist) -> Result<(), String> {
    let file = SourceFile {
        path: case.path,
        text: case.text,
    };
    let found = scan_text(&file, allowed);
    if found.len() == case.expect {
        return Ok(());
    }
    Err(format!("self-test: {} ({found:?})", case.failure))
}

/// The Google STUN host must be caught and a listed host must pass. Returns an error text when
/// the scanner is broken.
pub fn self_test() -> Result<(), String> {
    let allowed: Allowlist = ["stun.nextcloud.com".to_owned()].into_iter().collect();
    let cases = [
        Case {
            path: "self-test",
            text: "const s = 'stun:stun.l.google.com:19302'; // and stun1.l.google.com",
            expect: 2,
            failure: "stun.l.google.com was not caught",
        },
        Case {
            path: "self-test",
            text: "urls: ['turn:turn.other.net:3478', \"turns://TURN.Other.net:5349?transport=tcp\"]",
            expect: 2,
            failure: "a foreign turn: URL was not caught",
        },
        Case {
            path: "self-test",
            text: "'turn:stun.nextcloud.com:3478' 'turns:relay.example.org:5349' `turn:${host}:3478`",
            expect: 0,
            failure: "turn: false positives",
        },
        Case {
            path: "apps/e2e/x.ts",
            text: "'turn:turn.other.net:3478'",
            expect: 0,
            failure: "turn: false positives",
        },
        Case {
            path: "self-test",
            text: "urls: ['stun:stun.nextcloud.com:443', `stun:${host}:3478`, 'stun:relay.example:3478']",
            expect: 0,
            failure: "false positives",
        },
    ];
    cases.iter().try_for_each(|case| run(case, &allowed))
}
