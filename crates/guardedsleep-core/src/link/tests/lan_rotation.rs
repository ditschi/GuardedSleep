//! A rogue advertiser on the network must not starve the real listener of the four tries a
//! minute: the pairing's stored port comes first, the rest rotate (`offline-lan`, "Discovery
//! limits and residual exposure").

use super::common::*;
use crate::invite::InviteMailbox;
use crate::link::*;
use crate::mailbox::MailboxKind;
use crate::protocol::Role;

const STORED_PORT: u16 = 8787;
const REAL: &str = "192.168.1.30";

/// A parent whose pairing holds an old LAN address on `STORED_PORT`; nothing works.
fn parent_with_stored_port() -> Link {
    let mut c = cfg(Role::Parent);
    c.mailboxes.push(InviteMailbox {
        kind: MailboxKind::Lan,
        url: format!("ws://192.168.1.20:{STORED_PORT}"),
    });
    let mut l = Link::new(c).unwrap();
    l.handle(0, LinkInput::Start { entropy: 42 });
    l
}

/// A parent whose sockets all refuse, and the candidate URLs it opened with the time.
struct Scene {
    link: Link,
    tried: Vec<(u64, String)>,
}

/// One address the platform reports.
struct Sighting<'a> {
    host: &'a str,
    port: u16,
}

impl Scene {
    fn new() -> Self {
        Self {
            link: parent_with_stored_port(),
            tried: Vec::new(),
        }
    }

    /// The platform refuses every socket at once.
    fn refuse(&mut self, mut actions: Vec<LinkAction>, now: u64) {
        loop {
            let opened: Vec<_> = actions
                .iter()
                .filter_map(|a| match a {
                    LinkAction::OpenMailbox { id, url, .. } => Some((*id, url.clone())),
                    _ => None,
                })
                .collect();
            if opened.is_empty() {
                return;
            }
            actions = Vec::new();
            for (id, url) in opened {
                self.tried.push((now, url));
                let reason = "refused".to_owned();
                actions.extend(
                    self.link
                        .handle(now, LinkInput::MailboxClosed { id, reason }),
                );
            }
        }
    }

    fn report(&mut self, now: u64, s: &Sighting) {
        let (host, port) = (s.host.to_owned(), s.port);
        let a = self
            .link
            .handle(now, LinkInput::LanCandidate { host, port });
        self.refuse(a, now);
    }

    /// Ticks every 500 ms from `from` to `to`; the platform repeats `all` every 5 s.
    fn run(&mut self, (from, to): (u64, u64), all: &[(String, u16)]) {
        for t in (from..=to).step_by(500) {
            if t % 5_000 == 0 {
                for (host, port) in all {
                    self.report(t, &Sighting { host, port: *port });
                }
            }
            let a = self.link.handle(t, LinkInput::Tick);
            self.refuse(a, t);
        }
    }

    fn first_try(&self, port: u16) -> Option<u64> {
        let url = format!("ws://{REAL}:{port}");
        self.tried.iter().find(|(_, u)| *u == url).map(|(t, _)| *t)
    }

    /// 40 fakes on the stored port are seen at 1 s; the real listener on `port` shows up at 5 s.
    /// Returns when it was first tried, running until `until`.
    fn flooded(port: u16, until: u64) -> Option<u64> {
        let mut scene = Self::new();
        let mut all = fakes(40, STORED_PORT);
        for (host, p) in &all {
            scene.report(1_000, &Sighting { host, port: *p });
        }
        scene.run((1_500, 4_500), &all);
        all.push((REAL.to_owned(), port));
        scene.run((5_000, until), &all);
        scene.first_try(port)
    }
}

fn fakes(n: u32, port: u16) -> Vec<(String, u16)> {
    (0..n)
        .map(|i| (format!("192.168.2.{}", i + 1), port))
        .collect()
}

#[test]
fn a_real_listener_on_the_stored_port_is_tried_within_a_minute_of_forty_fakes() {
    let t = Scene::flooded(STORED_PORT, 120_000).expect("the real listener is tried");
    assert!(t <= 5_000 + 60_500, "tried at {t} ms");
}

#[test]
fn a_real_listener_on_another_port_is_reached_within_two_minutes_of_forty_stored_port_fakes() {
    let t = Scene::flooded(9_999, 300_000).expect("the real listener is tried");
    assert!(t <= 5_000 + 120_000, "tried at {t} ms");
}

#[test]
fn the_stored_port_is_tried_before_the_other_ports_once_a_mailbox_stops_working() {
    let mut scene = Scene::new();
    join_all(&mut scene.link, at(500), &[0]);
    // Reported in the order of a hostile network: the other ports first.
    let mut all = fakes(3, 9_000);
    all.push((REAL.to_owned(), STORED_PORT));
    for (host, port) in &all {
        scene.report(1_000, &Sighting { host, port: *port });
    }
    assert!(scene.tried.is_empty(), "a mailbox still works");
    let reason = "gone".into();
    let a = scene
        .link
        .handle(2_000, LinkInput::MailboxClosed { id: 0, reason });
    let first = a.iter().find_map(|x| match x {
        LinkAction::OpenMailbox { url, .. } if url.contains("192.168.2.") || url.contains(REAL) => {
            Some(url.clone())
        }
        _ => None,
    });
    assert_eq!(first, Some(format!("ws://{REAL}:{STORED_PORT}")));
}
