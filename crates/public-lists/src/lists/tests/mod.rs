use super::*;

mod date;
mod load;
mod validate;

use super::validate::Report;

/// A valid entry; tests override the fields they care about with struct update syntax.
pub fn stun() -> Stun {
    Stun {
        host: "a.example.net".into(),
        port: 3478,
        operator: "A".into(),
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
            stun(),
            Stun {
                port: 443,
                ..stun()
            },
            Stun {
                host: "b.example.net".into(),
                operator: "B".into(),
                ..stun()
            },
            Stun {
                host: "c.example.net".into(),
                operator: "C".into(),
                ..stun()
            },
        ],
    }
}
