use super::*;

mod date;
mod load;
mod validate;

use super::validate::Report;

pub fn stun(host: &str, port: u16, operator: &str) -> Stun {
    Stun {
        host: host.into(),
        port,
        operator: operator.into(),
        country: "DE".into(),
        privacy_policy: None,
        last_vetted: "2026-10-23".into(),
        status: Status::Active,
        notes: String::new(),
    }
}

pub fn today() -> Date {
    Date::parse("2026-10-25").unwrap()
}

pub fn project() -> ProjectServer {
    ProjectServer {
        host: "gs.example.net".into(),
        path: "/signaling".into(),
        operator: "Project".into(),
        country: "DE".into(),
        hoster: "Hoster".into(),
        privacy_policy: None,
        imprint: None,
        last_vetted: "2026-10-23".into(),
        status: ProjectStatus::Pending,
        notes: String::new(),
    }
}

pub fn good() -> Lists {
    Lists {
        project: project(),
        stun: vec![
            stun("a.example.net", 3478, "A"),
            stun("a.example.net", 443, "A"),
            stun("b.example.net", 3478, "B"),
            stun("c.example.net", 3478, "C"),
        ],
    }
}
