//! Catalogue checks: critical-key completeness, arguments, plural categories, length budgets
//! and `$meta`.

use super::parsed::signature;
use super::terminology::baby_outside_role;
use super::{
    CRITICAL_FILE, Catalogue, Locale, MARKERS, META_KEY, Parsed, lookup, plural_categories,
};
use crate::critical::rendered_len;
use crate::icu::{Node, parse, plural_nodes};

/// Outcome of [`validate`].
#[derive(Debug, Default, PartialEq)]
pub struct Report {
    /// Problems that fail every command.
    pub errors: Vec<String>,
    /// Locales that miss or break a critical key: `(locale, problem)`. Such a locale is not
    /// generated; the check fails and names the key.
    pub unshipped: Vec<(String, String)>,
}

impl Report {
    #[cfg(test)]
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty() && self.unshipped.is_empty()
    }

    /// Every problem as text.
    #[cfg(test)]
    pub fn all(&self) -> Vec<String> {
        let mut v = self.errors.clone();
        v.extend(
            self.unshipped
                .iter()
                .map(|(l, m)| format!("{l}: not shipped, {m}")),
        );
        v
    }

    pub fn unshipped_locales(&self) -> Vec<String> {
        let mut v: Vec<String> = self.unshipped.iter().map(|(l, _)| l.clone()).collect();
        v.dedup();
        v
    }

    /// A problem of one locale: critical ones leave it unshipped, the others fail the run.
    fn problem(&mut self, locale: &str, critical: bool, msg: String) {
        if critical {
            self.unshipped.push((locale.to_string(), msg));
        } else {
            self.errors.push(format!("{locale}: {msg}"));
        }
    }
}

fn validate_meta(cat: &Catalogue, rep: &mut Report) {
    for (l, m) in &cat.meta {
        if Locale(l).is_master() {
            if m.is_some() {
                rep.errors.push(format!(
                    "{l}: \"{META_KEY}\" is reserved for non-{} catalogues",
                    Locale::MASTER
                ));
            }
            continue;
        }
        let Some(m) = m else {
            rep.errors.push(format!(
                "{l}: missing \"{META_KEY}\" with \"default\": \"machineTranslated\" or \"reviewed\""
            ));
            continue;
        };
        validate_default_marker(l, m.default.as_deref(), rep);
        let flat = cat.get(Locale(l));
        for k in m.reviewed.iter().filter(|k| lookup(flat, k).is_none()) {
            rep.errors.push(format!(
                "{l}: \"{META_KEY}.reviewed\" lists unknown key \"{k}\""
            ));
        }
    }
}

fn validate_default_marker(locale: &str, default: Option<&str>, rep: &mut Report) {
    match default {
        Some(d) if MARKERS.contains(&d) => {}
        Some(d) => rep.errors.push(format!(
            "{locale}: \"{META_KEY}.default\" is \"{d}\", expected machineTranslated or reviewed"
        )),
        None => rep
            .errors
            .push(format!("{locale}: \"{META_KEY}.default\" is missing")),
    }
}

/// Parses every locale. Parse errors are attributed to the key: critical ones make the locale
/// unshipped.
fn parse_locales(cat: &Catalogue, rep: &mut Report) -> Vec<(String, Parsed)> {
    let mut parsed = Vec::new();
    for (l, flat) in &cat.locales {
        let mut ok = Parsed::new();
        for (k, m) in flat {
            match parse(m) {
                Ok(n) => ok.push((k.clone(), n)),
                Err(e) => rep.problem(
                    l,
                    cat.is_critical_in(Locale(l), k),
                    format!("\"{k}\": parse error: {e}"),
                ),
            }
        }
        parsed.push((l.clone(), ok));
    }
    parsed
}

/// Keys the master has and a locale misses (critical ones only) and keys a locale has extra.
fn check_key_sets(cat: &Catalogue, rep: &mut Report) {
    let master = cat.master();
    for (l, flat) in cat.locales.iter().filter(|(l, _)| !Locale(l).is_master()) {
        for (k, _) in master {
            if lookup(flat, k).is_none() && cat.critical.is_critical(k) {
                rep.unshipped
                    .push((l.clone(), format!("missing critical key \"{k}\"")));
            }
        }
        for (k, _) in flat {
            if lookup(master, k).is_none() {
                rep.errors.push(format!(
                    "{l}: extra key \"{k}\" (not in {})",
                    Locale::MASTER
                ));
            }
        }
    }
}

/// The per-message checks of one locale against the master.
struct LocaleCheck<'a> {
    cat: &'a Catalogue,
    master_ast: &'a Parsed,
    locale: &'a str,
    required: &'static [&'static str],
}

/// One message of a locale as the checks see it.
struct Message<'a> {
    key: &'a str,
    nodes: &'a [Node],
    /// A problem in a critical message leaves the locale unshipped instead of failing the run.
    critical: bool,
}

impl LocaleCheck<'_> {
    fn message(&self, rep: &mut Report, key: &str, nodes: &[Node]) {
        let msg = Message {
            key,
            nodes,
            critical: self.cat.is_critical_in(Locale(self.locale), key),
        };
        self.check_arguments(rep, &msg);
        self.check_plurals(rep, &msg);
        self.check_budget(rep, &msg);
    }

    fn check_arguments(&self, rep: &mut Report, msg: &Message) {
        let l = self.locale;
        if Locale(l).is_master() {
            return;
        }
        let key = msg.key;
        let Some((_, master_nodes)) = self.master_ast.iter().find(|(k, _)| k == key) else {
            return;
        };
        let (a, b) = (signature(master_nodes), signature(msg.nodes));
        if a != b {
            rep.problem(
                l,
                msg.critical,
                format!(
                    "\"{key}\": arguments differ from {m} ({m}: [{a}], {l}: [{b}])",
                    m = Locale::MASTER
                ),
            );
        }
    }

    fn check_plurals(&self, rep: &mut Report, msg: &Message) {
        let (l, key) = (self.locale, msg.key);
        for pl in plural_nodes(msg.nodes) {
            let Node::Plural { name, cases } = pl else {
                continue;
            };
            let missing = self
                .required
                .iter()
                .filter(|c| !cases.iter().any(|x| x.sel == **c));
            for c in missing {
                rep.problem(
                    l,
                    msg.critical,
                    format!(
                        "\"{key}\": plural \"{name}\" lacks required category \"{c}\" for locale {l}"
                    ),
                );
            }
        }
    }

    fn check_budget(&self, rep: &mut Report, msg: &Message) {
        let key = msg.key;
        let Some(budget) = self.cat.critical.budget(key) else {
            return;
        };
        let len = rendered_len(msg.nodes);
        if len > budget {
            rep.errors.push(format!(
                "{}: \"{key}\": {len} characters exceed the critical length budget of {budget}",
                self.locale
            ));
        }
    }
}

/// Critical-key completeness, argument and plural checks, length budgets and `$meta`.
/// Missing non-critical keys are fine: they fall back to the master in the output.
pub fn validate(cat: &Catalogue) -> Report {
    let mut rep = Report::default();
    let master_keys: Vec<&str> = cat.master().iter().map(|(k, _)| k.as_str()).collect();
    for p in cat.critical.stale(&master_keys) {
        rep.errors.push(format!(
            "{CRITICAL_FILE}: pattern \"{p}\" matches no key in {}.json (renamed or removed key?)",
            Locale::MASTER
        ));
    }
    rep.errors.extend(baby_outside_role(cat.master()));
    validate_meta(cat, &mut rep);
    let parsed = parse_locales(cat, &mut rep);
    check_key_sets(cat, &mut rep);
    let master_ast = &parsed
        .iter()
        .find(|(l, _)| Locale(l).is_master())
        .expect("master")
        .1;
    for (l, msgs) in &parsed {
        let required = match plural_categories(l) {
            Ok(r) => r,
            Err(e) => {
                rep.errors.push(e);
                continue;
            }
        };
        let check = LocaleCheck {
            cat,
            master_ast,
            locale: l,
            required,
        };
        for (key, nodes) in msgs {
            check.message(&mut rep, key, nodes);
        }
    }
    rep
}
