//! Assertion evaluation over a finished run.
//!
//! An assertion names one discriminating field (`event`, `never`, `state`, ...); the first checker
//! of [`CHECKERS`] whose field is set decides it.

use crate::scenario::{Assertion, Scenario};
use crate::world::World;

mod describe;
mod events;
mod network;
mod status;
mod subject;

use describe::describe;
use subject::Subject;

pub struct Check {
    pub ok: bool,
    pub text: String,
}

/// The verdict of one assertion and what it saw.
struct Outcome {
    ok: bool,
    detail: String,
}

impl Outcome {
    fn new(ok: bool, detail: impl Into<String>) -> Outcome {
        Outcome {
            ok,
            detail: detail.into(),
        }
    }
}

/// Decides the assertion when its own field is set, else `None`.
type Checker = fn(&Subject) -> Option<Outcome>;

/// In priority order: the first checker whose field is set wins.
const CHECKERS: [Checker; 11] = [
    events::same_event_as,
    events::event,
    events::never,
    status::state,
    status::max_level,
    status::reaches_level,
    events::sent_signal,
    network::preauth,
    network::attempts,
    network::attempt_turn_valid,
    events::joined,
];

pub fn evaluate(world: &World, sc: &Scenario) -> Vec<Check> {
    sc.assert
        .iter()
        .map(|a| {
            let outcome = check_one(world, a);
            Check {
                ok: outcome.ok,
                text: format!("{} -> {}", describe(a), outcome.detail),
            }
        })
        .collect()
}

fn check_one(world: &World, a: &Assertion) -> Outcome {
    let Some(subject) = Subject::new(world, a) else {
        return Outcome::new(false, format!("unknown peer {}", a.peer));
    };
    CHECKERS
        .iter()
        .find_map(|check| check(&subject))
        .unwrap_or_else(|| Outcome::new(false, "assertion has no discriminating field"))
}
