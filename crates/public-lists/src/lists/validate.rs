//! Entry rules plus the build minimums. `errors` fail the build, `warnings` do not.

use std::collections::BTreeSet;

use super::rules::Rule;
use super::{Date, Lists, ProjectServer, STALE_AFTER_MONTHS};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl Report {
    fn error(&mut self, problem: String) {
        self.errors.push(problem);
    }
}

/// The fields every entry kind shares, with the entry's name for messages.
struct Common<'a> {
    what: &'a str,
    operator: &'a str,
    country: &'a str,
    policy: Option<&'a str>,
    last_vetted: &'a str,
}

impl Common<'_> {
    fn check(&self, today: Date, report: &mut Report) {
        let what = self.what;
        if !Rule::PlainText.accepts(self.operator) {
            report.error(format!("{what}: operator must be plain printable text"));
        }
        if !Rule::Country.accepts(self.country) {
            report.error(format!(
                "{what}: country {:?} is not an EU, EEA or CH ISO 3166-1 alpha-2 code",
                self.country
            ));
        }
        if self
            .policy
            .is_some_and(|link| !Rule::HttpsLink.accepts(link))
        {
            report.error(format!("{what}: privacy_policy must be an https:// link"));
        }
        self.check_vetted(today, report);
    }

    fn check_vetted(&self, today: Date, report: &mut Report) {
        let (what, last_vetted) = (self.what, self.last_vetted);
        match Date::parse(last_vetted) {
            None => report.error(format!(
                "{what}: last_vetted {last_vetted:?} is not YYYY-MM-DD"
            )),
            Some(d) if d > today => {
                report.error(format!(
                    "{what}: last_vetted {last_vetted} is in the future"
                ));
            }
            Some(d) if d.is_stale(today) => {
                report.warnings.push(format!(
                    "{what}: last vetted {last_vetted} is more than {STALE_AFTER_MONTHS} months ago, re-vet it"
                ));
            }
            Some(_) => {}
        }
    }
}

/// Entry rules plus the build minimums. `errors` fail the build, `warnings` do not.
pub fn validate(lists: &Lists, today: Date) -> Report {
    let mut report = Report::default();
    let mut endpoints = BTreeSet::new();
    for s in &lists.stun {
        let what = format!("stun {}:{}", s.host, s.port);
        if !Rule::Host.accepts(&s.host) {
            report.error(format!("{what}: host must be a lower-case DNS name"));
        }
        if s.port == 0 {
            report.error(format!("{what}: port must be 1-65535"));
        }
        if !endpoints.insert((s.host.clone(), s.port)) {
            report.error(format!("{what}: listed twice"));
        }
        let common = Common {
            what: &what,
            operator: &s.operator,
            country: &s.country,
            policy: s.privacy_policy.as_deref(),
            last_vetted: &s.last_vetted,
        };
        common.check(today, &mut report);
    }
    if lists.active_stun().next().is_none() {
        report.error("STUN list is empty: it needs at least one active entry".into());
    }
    validate_project(&lists.project, today, &mut report);
    report
}

const PROJECT: &str = "project server";

/// The project server entry. With `status: pending` the policy links may be null, so the server
/// can land before the owner has the pages; `live` needs both as https:// links.
fn validate_project(p: &ProjectServer, today: Date, report: &mut Report) {
    check_project_address(p, report);
    if !Rule::PlainText.accepts(&p.hoster) {
        report.error(format!("{PROJECT}: hoster must be plain printable text"));
    }
    check_project_links(p, report);
    let common = Common {
        what: PROJECT,
        operator: &p.operator,
        country: &p.country,
        policy: p.privacy_policy.as_deref(),
        last_vetted: &p.last_vetted,
    };
    common.check(today, report);
}

fn check_project_address(p: &ProjectServer, report: &mut Report) {
    if !Rule::Host.accepts(&p.host) {
        report.error(format!("{PROJECT}: host must be a lower-case DNS name"));
    }
    if !Rule::WsPath.accepts(&p.path) {
        report.error(format!(
            "{PROJECT}: path must start with / and use only letters, digits and /-_."
        ));
    }
}

/// The imprint must be an https:// link if present; a live server needs both pages.
fn check_project_links(p: &ProjectServer, report: &mut Report) {
    if p.imprint
        .as_deref()
        .is_some_and(|link| !Rule::HttpsLink.accepts(link))
    {
        report.error(format!("{PROJECT}: imprint must be an https:// link"));
    }
    if !p.is_live() {
        return;
    }
    if p.privacy_policy.is_none() {
        report.error(format!(
            "{PROJECT}: status live needs a privacy_policy https:// link"
        ));
    }
    if p.imprint.is_none() {
        report.error(format!(
            "{PROJECT}: status live needs an imprint https:// link"
        ));
    }
}
