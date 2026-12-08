//! Opening the default browser on the local UI (local PC mode, ADR-021 section 1), so nobody has
//! to type `localhost:<port>`.
//!
//! The command comes from a fixed table per OS and only ever receives the loopback URL the binary
//! built itself: no shell, no user-supplied text.

use std::process::{Command, Stdio};

/// The program and arguments that open `url` in the default browser on `os`
/// (`std::env::consts::OS`). `None` on systems without a known launcher.
pub fn launcher(os: &str, url: &str) -> Option<(&'static str, Vec<String>)> {
    match os {
        "linux" | "freebsd" | "openbsd" | "netbsd" => Some(("xdg-open", vec![url.to_owned()])),
        "macos" => Some(("open", vec![url.to_owned()])),
        // The empty string is the window title `start` would otherwise take from the URL.
        "windows" => Some((
            "cmd",
            vec!["/C".into(), "start".into(), String::new(), url.to_owned()],
        )),
        _ => None,
    }
}

/// The loopback URL of the UI listener; `localhost` keeps the page a secure context.
pub fn ui_url(port: u16) -> String {
    format!("http://localhost:{port}/")
}

/// Starts the launcher and does not wait for it. Returns whether it could be started; a failure
/// is not fatal because the URL is printed as well.
pub fn open(url: &str) -> bool {
    let Some((program, args)) = launcher(std::env::consts::OS, url) else {
        return false;
    };
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_url_is_localhost_with_the_ui_port() {
        assert_eq!(ui_url(8080), "http://localhost:8080/");
    }

    // spec: offline-lan/starting-local-mode
    #[test]
    fn every_desktop_os_has_a_launcher_that_receives_only_the_url() {
        for os in ["linux", "macos", "windows"] {
            let (_, args) = launcher(os, "http://localhost:1/").expect(os);
            assert!(args.iter().any(|a| a == "http://localhost:1/"), "{os}");
        }
    }

    #[test]
    fn an_unknown_os_opens_nothing() {
        assert!(launcher("plan9", "http://localhost:1/").is_none());
    }
}
