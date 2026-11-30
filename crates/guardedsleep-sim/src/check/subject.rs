//! The peer an assertion is about and the window it looks at.

use serde_json::Value;

use crate::scenario::Assertion;
use crate::world::{Actor, World};

pub struct Subject<'a> {
    pub world: &'a World,
    pub actor: &'a Actor,
    /// The actor's index in `world.actors`.
    pub ix: usize,
    pub a: &'a Assertion,
    lo: u64,
    hi: u64,
}

/// Whether every field of `want` is in `have` (objects match by subset, anything else by equality).
fn subset(want: &Value, have: &Value) -> bool {
    match (want, have) {
        (Value::Object(w), Value::Object(h)) => w
            .iter()
            .all(|(k, v)| h.get(k).is_some_and(|hv| subset(v, hv))),
        _ => want == have,
    }
}

impl<'a> Subject<'a> {
    /// `None` when the assertion names a peer the run does not have.
    pub fn new(world: &'a World, a: &'a Assertion) -> Option<Subject<'a>> {
        let ix = world.actor_ix(&a.peer)?;
        let [lo, hi] = a.within_ms.unwrap_or([0, world.end]);
        Some(Subject {
            world,
            actor: &world.actors[ix],
            ix,
            a,
            lo,
            hi,
        })
    }

    /// The window start, where level queries begin.
    pub fn window_start(&self) -> u64 {
        self.lo
    }

    pub fn in_window(&self, t: u64) -> bool {
        t >= self.lo && t <= self.hi
    }

    /// `(time, ms since the last contact)` of the peer's events of that type that satisfy the
    /// window, the `where` filter and the contact range.
    pub fn matching(&self, name: &str) -> Vec<(u64, u64)> {
        let a = self.a;
        self.actor
            .events
            .iter()
            .filter(|e| {
                self.in_window(e.t)
                    && e.ev["type"] == name
                    && a.where_.as_ref().is_none_or(|w| subset(w, &e.ev))
                    && a.since_last_contact_ms
                        .is_none_or(|[l, h]| e.since_contact >= l && e.since_contact <= h)
            })
            .map(|e| (e.t, e.since_contact))
            .collect()
    }
}
