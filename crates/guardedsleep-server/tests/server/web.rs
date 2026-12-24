//! The static web UI: files, SPA fallback, CSP and startup errors.

use std::net::SocketAddr;

use crate::support::*;

#[tokio::test]
async fn serves_the_web_ui_with_spa_fallback_and_keeps_health_and_websocket() {
    let dir = web_dir("public");
    let srv = run(&["--serve-web", dir.to_str().unwrap()], &NO_LIMITS).await;
    let addr = srv.signaling_addr;
    let (status, _, body) = http_get(addr, "/", &[]).await;
    assert_eq!(status, 200);
    assert!(body.contains("index-marker"));
    let (_, _, body) = http_get(addr, "/app.js", &[]).await;
    assert!(body.contains("asset-marker"));
    let (status, _, body) = http_get(addr, "/some/client/route", &[]).await;
    assert_eq!(status, 200);
    assert!(body.contains("index-marker"));
    let (status, head, _) = http_get(addr, "/../../etc/passwd", &[]).await;
    assert!(
        status == 200 || status == 404 || status == 400,
        "status {status}"
    );
    assert!(!head.contains("root:"));
    let (_, _, body) = http_get(addr, "/healthz", &[]).await;
    assert_eq!(body, "ok\n");
    let mut c = Client::connect(addr, "/signaling").await;
    c.send(json!({"type":"ping"})).await;
    assert_eq!(c.recv().await["type"], "pong");
    srv.shutdown().await;
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn source_redirects_to_the_repository_with_and_without_the_web_ui() {
    let dir = web_dir("source");
    let serve_web = ["--serve-web", dir.to_str().unwrap()];
    for args in [&[][..], &serve_web[..]] {
        let srv = run(args, &NO_LIMITS).await;
        for path in ["/source", "/signaling/source"] {
            let (status, head, _) = http_get(srv.signaling_addr, path, &[]).await;
            assert_eq!(status, 303, "{path}");
            let head = head.to_ascii_lowercase();
            assert!(
                head.contains("location: https://github.com/ditschi/guardedsleep\r\n"),
                "{path}: {head}"
            );
        }
        srv.shutdown().await;
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// The lower-cased line of the header `name` in the answer of `path` (status 200 expected).
async fn response_header(addr: SocketAddr, path: &str, name: &str) -> String {
    let (status, head, _) = http_get(addr, path, &[]).await;
    assert_eq!(status, 200, "{path}");
    let head = head.to_ascii_lowercase();
    head.lines()
        .find(|l| l.starts_with(&format!("{name}:")))
        .unwrap_or_else(|| panic!("no {name} header on {path}: {head}"))
        .to_string()
}

#[tokio::test]
async fn web_ui_carries_the_csp_with_the_origins_of_the_web_build() {
    let dir = web_dir("csp");
    std::fs::write(
        dir.join("csp-connect-origins.json"),
        r#"{"origins":["wss://relay.example.org"]}"#,
    )
    .unwrap();
    let srv = run(&["--serve-web", dir.to_str().unwrap()], &NO_LIMITS).await;
    let addr = srv.signaling_addr;
    for path in ["/", "/app.js", "/some/client/route"] {
        let line = response_header(addr, path, "content-security-policy").await;
        for part in [
            "default-src 'self'",
            "script-src 'self' 'wasm-unsafe-eval'",
            "connect-src 'self' wss://relay.example.org;",
            "object-src 'none'",
            "base-uri 'none'",
            "frame-ancestors 'none'",
            "require-trusted-types-for 'script'",
            "trusted-types guardedsleep svelte-trusted-html",
        ] {
            assert!(line.contains(part), "{path}: {part} missing in {line}");
        }
        assert!(!line.contains("unsafe-inline"), "{line}");
    }
    srv.shutdown().await;
    std::fs::remove_dir_all(dir).unwrap();
}

// spec: web-client/web-parent-measures (the server half of the I-4 hardening: the microphone is
// allowed to this origin only, so an embedded frame can never reach it)
#[tokio::test]
async fn web_ui_allows_the_microphone_to_its_own_origin_only() {
    let dir = web_dir("permissions-policy");
    let srv = run(&["--serve-web", dir.to_str().unwrap()], &NO_LIMITS).await;
    let addr = srv.signaling_addr;
    for path in ["/", "/app.js", "/some/client/route"] {
        let line = response_header(addr, path, "permissions-policy").await;
        assert!(line.contains("microphone=(self)"), "{path}: {line}");
        assert!(line.contains("geolocation=()"), "{path}: {line}");
    }
    srv.shutdown().await;
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn a_broken_csp_origins_file_is_a_startup_error() {
    let dir = web_dir("csp-bad");
    std::fs::write(
        dir.join("csp-connect-origins.json"),
        r#"{"origins":["https://not-a-websocket.example"]}"#,
    )
    .unwrap();
    assert!(
        try_run(&["--no-stun", "--serve-web", dir.to_str().unwrap()], &[])
            .await
            .is_err()
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn missing_web_dir_is_a_startup_error() {
    let started = try_run(&["--no-stun", "--serve-web", "/nonexistent/gs"], &[]).await;
    assert!(started.is_err());
}
