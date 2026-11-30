//! Lint: no public STUN or TURN host outside `data/stun-servers.json` and the project server in
//! client source or configuration (AGENTS.md section 7.1, spec `signaling-relay` "Client ICE
//! configuration").
//!
//! A TURN host shows up only as a `turn:` / `turns:` URL. Test hosts under `apps/e2e`, `docker/`
//! and `scripts/poc/` may name any TURN host (the gate and the e2e suite run their own coturn).
//!
//! A STUN host shows up in two shapes: a `stun:` / `stuns:` URL, or a bare host name that starts
//! with `stun` (`stun.l.google.com`, `stun1.example.org`). Dynamic hosts (`stun:${host}:3478`, the
//! built-in STUN of a configured relay), reserved documentation and test names, loopback and
//! private literals are fine: they are not a public service.

mod host;
mod hosts;
mod self_test;
mod syntax;
mod tree;

pub use host::Allowlist;
pub use self_test::self_test;
pub use tree::scan_tree;

use hosts::{Keyword, Sighting};

/// Paths where `turn:` / `turns:` URLs may name any host (test fixtures and the gate stack).
const TURN_TEST_PATHS: &[&str] = &["apps/e2e/", "docker/", "scripts/poc/"];

/// A text and the path it was read from.
pub struct SourceFile<'a> {
    pub path: &'a str,
    pub text: &'a str,
}

/// Findings in one text: each is `"<path>:<line>: <host>"`.
/// `allowed` holds the `data/stun-servers.json` hosts and the project server host.
pub fn scan_text(file: &SourceFile, allowed: &Allowlist) -> Vec<String> {
    let path = file.path;
    let unlisted = |sighting: &Sighting| !allowed.permits(&sighting.host);
    let mut out: Vec<String> = file
        .hosts_named(Keyword::Stun)
        .iter()
        .filter(|s| unlisted(s))
        .map(|s| {
            format!(
                "{path}:{}: STUN host {} is not in data/stun-servers.json",
                s.line, s.host.0
            )
        })
        .collect();
    if !TURN_TEST_PATHS.iter().any(|p| path.starts_with(p)) {
        out.extend(
            file.hosts_named(Keyword::Turn)
                .iter()
                .filter(|s| unlisted(s))
                .map(|s| {
                    format!(
                        "{path}:{}: TURN host {} is not the project server or in data/stun-servers.json",
                        s.line, s.host.0
                    )
                }),
        );
    }
    out
}

#[cfg(test)]
mod tests;
