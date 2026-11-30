//! Assertions about the link status of a peer: its state at a time and the levels it reached.

use super::{Outcome, Subject};
use crate::world::Actor;

/// The level in force at `t`: the last status at or before it.
fn level_at(actor: &Actor, t: u64) -> u8 {
    actor
        .statuses
        .iter()
        .take_while(|(st, _)| *st <= t)
        .last()
        .map_or(0, |(_, s)| s.level)
}

impl Subject<'_> {
    /// The highest level in the window, counting the level in force when it opens.
    fn top_level(&self) -> u8 {
        self.actor
            .statuses
            .iter()
            .filter(|(t, _)| self.in_window(*t))
            .map(|(_, s)| s.level)
            .chain(std::iter::once(level_at(self.actor, self.window_start())))
            .max()
            .unwrap_or(0)
    }
}

pub fn state(s: &Subject) -> Option<Outcome> {
    let want = s.a.state.as_ref()?;
    let Some(at) = s.a.at_ms else {
        return Some(Outcome::new(false, "`state` needs `at_ms`"));
    };
    let last = s.actor.statuses.iter().take_while(|(t, _)| *t <= at).last();
    let Some((t, status)) = last else {
        return Some(Outcome::new(false, format!("no status before {at}")));
    };
    let got = serde_json::to_value(status.state).unwrap_or_default();
    let mut ok = got.as_str() == Some(want.as_str());
    if let Some(k) = &s.a.key {
        ok &= status.key.as_deref() == Some(k.as_str());
    }
    if let Some(l) = s.a.level {
        ok &= status.level == l;
    }
    Some(Outcome::new(
        ok,
        format!(
            "state {got} level {} key {:?} (since {t})",
            status.level, status.key
        ),
    ))
}

pub fn max_level(s: &Subject) -> Option<Outcome> {
    let max = s.a.max_level?;
    let top = s.top_level();
    Some(Outcome::new(top <= max, format!("max level {top}")))
}

pub fn reaches_level(s: &Subject) -> Option<Outcome> {
    let min = s.a.reaches_level?;
    let top = s.top_level();
    Some(Outcome::new(top >= min, format!("max level {top}")))
}
