use super::*;

fn allowed() -> Allowlist {
    [
        "stun.nextcloud.com".to_owned(),
        "stun.t-online.de".to_owned(),
    ]
    .into_iter()
    .collect()
}

fn scan(file: &SourceFile) -> Vec<String> {
    scan_text(file, &allowed())
}

#[test]
fn google_stun_is_caught_in_every_shape() {
    // spec: signaling-relay/google-stun-in-the-code
    for text in [
        "iceServers: [{ urls: 'stun:stun.l.google.com:19302' }]",
        "stuns://stun.l.google.com",
        "host = \"stun1.l.google.com\"",
        "STUN:STUN.L.GOOGLE.COM:19302",
        "url(\"stun:stun.l.google.com\")",
    ] {
        assert!(!scan(&SourceFile { path: "f", text }).is_empty(), "{text}");
    }
}

#[test]
fn the_self_test_passes() {
    assert_eq!(self_test(), Ok(()));
}

#[test]
fn listed_dynamic_and_reserved_hosts_pass() {
    for text in [
        "stun:stun.nextcloud.com:443",
        "'stun:stun.t-online.de:3478'",
        "`stun:${host}:3478`",
        "\"stun:$host:$PORT\"",
        "stun:[$host]:3478",
        "stun:[::1]:3478",
        "stun:127.0.0.1:3478",
        "stun:relay.example.org:3478",
        "stun:box.example:3478",
        "a built-in STUN server",
        "stun: nothing here",
        "const stunUrls = []",
        "fn run_stun_server()",
        "nostun.example.invalid",
    ] {
        assert_eq!(
            scan(&SourceFile { path: "f", text }),
            Vec::<String>::new(),
            "{text}"
        );
    }
}

#[test]
fn foreign_turn_hosts_are_caught_listed_and_test_paths_pass() {
    for text in [
        "urls: 'turn:turn.other.net:3478'",
        "turns:turn.other.net:5349?transport=tcp",
        "TURN://turn.other.net",
        "turns://[2001:db8::1]:5349",
    ] {
        let got = scan(&SourceFile { path: "a.ts", text });
        // the IPv6 literal is exempt like for STUN; the rest is caught
        assert_eq!(got.len(), usize::from(!text.contains('[')), "{text}");
    }
    assert!(
        scan(&SourceFile {
            path: "a.ts",
            text: "turn:turn.other.net:3478"
        })[0]
            .contains("TURN host")
    );
    for text in [
        "turn:stun.nextcloud.com:3478",
        "turn:${host}:3478",
        "turns:relay.example.org:5349",
        "turn: nothing, turnstile, return turn:",
        "turn_credentials",
    ] {
        assert!(
            scan(&SourceFile { path: "a.ts", text }).is_empty(),
            "{text}"
        );
    }
    for path in ["apps/e2e/t.ts", "docker/turn/c.yaml", "scripts/poc/g.sh"] {
        assert!(
            scan(&SourceFile {
                path,
                text: "turn:turn.other.net:3478"
            })
            .is_empty()
        );
    }
}

#[test]
fn a_finding_names_file_line_and_host() {
    let got = scan(&SourceFile {
        path: "a/b.kt",
        text: "x\nval u = \"stun:stun.provider.net:3478\"",
    });
    assert_eq!(
        got,
        ["a/b.kt:2: STUN host stun.provider.net is not in data/stun-servers.json"]
    );
}
