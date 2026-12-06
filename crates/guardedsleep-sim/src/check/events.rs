//! Assertions about the events and messages of a peer.

use super::{Outcome, Subject};

/// Whether `n` satisfies `count`, or the `count_min` / `count_max` range (default: at least one).
fn count_ok(a: &crate::scenario::Assertion, n: usize) -> bool {
    if let Some(c) = a.count {
        return n == c;
    }
    n >= a.count_min.unwrap_or(usize::from(a.count_max.is_none()))
        && a.count_max.is_none_or(|m| n <= m)
}

pub fn event(s: &Subject) -> Option<Outcome> {
    let m = s.matching(s.a.event.as_ref()?);
    Some(Outcome::new(
        count_ok(s.a, m.len()),
        format!("{} match(es) {:?}", m.len(), m),
    ))
}

pub fn never(s: &Subject) -> Option<Outcome> {
    let m = s.matching(s.a.never.as_ref()?);
    Some(Outcome::new(
        m.is_empty(),
        format!("{} match(es) {:?}", m.len(), m),
    ))
}

pub fn sent_signal(s: &Subject) -> Option<Outcome> {
    let kind = s.a.sent_signal.as_ref()?;
    let n = s
        .actor
        .sent_signals
        .iter()
        .filter(|(t, k)| s.in_window(*t) && k == kind)
        .count();
    Some(Outcome::new(count_ok(s.a, n), format!("{n} message(s)")))
}

pub fn joined(s: &Subject) -> Option<Outcome> {
    let want = s.a.joined?;
    let n = s.actor.welcomes.iter().filter(|t| s.in_window(**t)).count();
    Some(Outcome::new((n > 0) == want, format!("{n} welcome(s)")))
}

/// The first real noise alert's event id of `actor`, if it got one.
fn first_event_id(actor: &crate::world::Actor) -> Option<u64> {
    actor
        .events
        .iter()
        .find(|e| e.ev["type"] == "noise_alert" && e.ev["probe"] == false)
        .and_then(|e| e.ev["event_id"].as_u64())
}

pub fn same_event_as(s: &Subject) -> Option<Outcome> {
    let other = s.a.same_event_as.as_ref()?;
    let Some(ix) = s.world.actor_ix(other) else {
        return Some(Outcome::new(false, format!("unknown peer {other}")));
    };
    let (mine, theirs) = (first_event_id(s.actor), first_event_id(&s.world.actors[ix]));
    Some(Outcome::new(
        mine.is_some() && mine == theirs,
        format!("event ids {mine:?} and {theirs:?}"),
    ))
}
