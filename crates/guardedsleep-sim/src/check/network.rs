//! Assertions about what a peer sent to the relay and which attempts its core asked for.

use super::{Outcome, Subject};
use guardedsleep_core::ice::IceServer;

pub fn preauth(s: &Subject) -> Option<Outcome> {
    let want = s.a.preauth.as_ref()?;
    let frames: Vec<&str> = s
        .world
        .preauth
        .iter()
        .filter(|(i, _)| *i == s.ix)
        .map(|(_, t)| t.as_str())
        .collect();
    let ok = !frames.is_empty() && frames.iter().all(|f| f == want);
    Some(Outcome::new(
        ok,
        format!("{} frame(s) before hello: {frames:?}", frames.len()),
    ))
}

pub fn attempts(s: &Subject) -> Option<Outcome> {
    let want = s.a.attempts?;
    let n = s
        .world
        .attempts
        .iter()
        .filter(|(actor, t)| *actor == s.ix && s.in_window(*t))
        .count();
    Some(Outcome::new(
        n == want,
        format!("{n} attempt(s) created (want {want})"),
    ))
}

/// Whether one of the entries carries a TURN credential that has not expired at `wall_s` (the user
/// name starts with the expiry in Unix seconds).
fn has_live_credential(list: &[IceServer], wall_s: u64) -> bool {
    list.iter().any(|e| {
        e.username
            .as_deref()
            .and_then(|u| u.split(':').next())
            .and_then(|x| x.parse::<u64>().ok())
            .is_some_and(|expiry| expiry > wall_s)
    })
}

pub fn attempt_turn_valid(s: &Subject) -> Option<Outcome> {
    let want = s.a.attempt_turn_valid?;
    let mine: Vec<_> = s
        .world
        .attempt_ice
        .iter()
        .filter(|(actor, t, _)| *actor == s.ix && s.in_window(*t))
        .collect();
    let stale = mine
        .iter()
        .filter(|(_, t, list)| !has_live_credential(list, s.world.wall_base + *t / 1_000))
        .count();
    let ok = !mine.is_empty() && (stale == 0) == want;
    Some(Outcome::new(
        ok,
        format!(
            "{} attempt(s), {stale} without a live TURN credential",
            mine.len()
        ),
    ))
}
