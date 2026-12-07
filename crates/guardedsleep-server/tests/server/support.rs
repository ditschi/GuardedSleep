//! Starting servers and the fixtures the test modules share.

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;

use clap::Parser;
use guardedsleep_server::config::{Cli, Config, Limits};
use guardedsleep_server::turn::IceConfig;
use guardedsleep_server::{RunningServer, start};
use serde_json::Value;

pub use crate::common::{
    Client, PAGE_COOKIE, PAGE_TOKEN, ROOM_V3, Request, hello, http_get, http_request,
};
pub use serde_json::json;

/// Flags that bind the server to an ephemeral loopback port.
const LOOPBACK: [&str; 4] = ["guardedsleep-server", "--bind", "127.0.0.1", "--port"];

/// Starts a server from `args` and `env`, or reports why it could not start.
pub async fn try_run(args: &[&str], env: &[(&str, &str)]) -> io::Result<RunningServer> {
    try_run_with(args, env, |cfg| cfg).await
}

/// [`try_run`] with a last change to the configuration (the test seams).
pub async fn try_run_with(
    args: &[&str],
    env: &[(&str, &str)],
    tweak: impl FnOnce(Config) -> Config,
) -> io::Result<RunningServer> {
    let mut argv = LOOPBACK.to_vec();
    argv.push("0");
    argv.extend_from_slice(args);
    let env: HashMap<String, String> = env
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    let limits = Limits::from_lookup(|k| env.get(k).cloned());
    let ice = IceConfig::from_lookup(|k| env.get(k).cloned()).unwrap();
    let cfg = Config::new(Cli::parse_from(argv), limits)
        .unwrap()
        .with_ice(ice)
        .with_page_token(PAGE_TOKEN);
    start(tweak(cfg)).await
}

/// A server without STUN, so tests need no UDP port.
pub async fn run(args: &[&str], env: &[(&str, &str)]) -> RunningServer {
    let mut flags = vec!["--no-stun"];
    flags.extend_from_slice(args);
    try_run(&flags, env).await.unwrap()
}

/// A server that answers STUN on an ephemeral UDP port.
pub async fn run_stun(args: &[&str]) -> RunningServer {
    let mut flags = vec!["--stun-port", "0"];
    flags.extend_from_slice(args);
    try_run(&flags, &[]).await.unwrap()
}

/// Limits off, like the retired Node tests.
pub const NO_LIMITS: [(&str, &str); 2] = [
    ("SIGNALING_HELLO_RATE_PER_MIN", "0"),
    ("SIGNALING_NEW_ROOM_RATE_PER_MIN", "0"),
];

/// [`NO_LIMITS`] plus `extra`, which wins where both name a variable.
pub fn no_limits_but<'a>(extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut env = NO_LIMITS.to_vec();
    env.extend_from_slice(extra);
    env
}

/// Connects and sends a hello; the answers are left to read.
pub async fn join(addr: SocketAddr, role: &str, room: &str, version: u32) -> Client {
    let mut c = Client::connect(addr, "/").await;
    c.send(hello(role, room, version)).await;
    c
}

/// Reads the `welcome`, `members` and `peer` messages of a first member and returns the welcome.
pub async fn read_join(c: &mut Client) -> Value {
    let welcome = c.recv().await;
    assert_eq!(welcome["type"], "welcome");
    assert_eq!(c.recv().await["type"], "members");
    assert_eq!(c.recv().await["type"], "peer");
    welcome
}

/// A directory with an `index.html` and an asset, removed by the caller.
pub fn web_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gs-web-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("index.html"),
        "<!doctype html><title>gs</title>index-marker",
    )
    .unwrap();
    std::fs::write(dir.join("app.js"), "console.log('asset-marker')").unwrap();
    dir
}
