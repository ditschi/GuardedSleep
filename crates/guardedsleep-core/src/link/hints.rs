//! The calm hints: raised and cleared by the steps that know their cause, emitted only on change.

use super::action::LinkAction;
use super::event::{LinkEvent, emit};
use super::state::Link;

impl Link {
    /// Raises or clears a calm hint, emitting only on change.
    pub(super) fn set_hint(&mut self, key: &'static str, active: bool, out: &mut Vec<LinkAction>) {
        let present = self.hints.contains(&key);
        if active == present {
            return;
        }
        if active {
            self.hints.push(key);
        } else {
            self.hints.retain(|k| *k != key);
        }
        emit(
            out,
            LinkEvent::Hint {
                key: key.to_owned(),
                active,
            },
        );
    }
}
