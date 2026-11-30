//! Test-only record of which grouped input handler of `handle.rs` an input reached, and whether
//! it fell into the handler's catch-all arm. Each group ends in `_ => {}`, so an input listed in
//! the wrong group would be ignored without a trace; the routing test reads this record. Outside
//! tests both functions are empty and compile away: production behaviour is unchanged.

/// The handler an input is routed to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    /// Taken by `handle` itself before `dispatch` (the wall clock setter).
    Handle,
    Lifecycle,
    Mailbox,
    Attempt,
    Baby,
    Parent,
    ParentTalk,
    BabyTalk,
}

#[cfg(test)]
pub(super) use record::{Visit, take};

/// The input entered the handler of `group` (before its role check).
#[cfg(test)]
pub(super) fn reached(group: Group) {
    record::push(group, false);
}

/// The input hit the catch-all arm of the handler of `group`.
#[cfg(test)]
pub(super) fn ignored(group: Group) {
    record::push(group, true);
}

#[cfg(not(test))]
#[inline(always)]
pub(super) fn reached(_group: Group) {}

#[cfg(not(test))]
#[inline(always)]
pub(super) fn ignored(_group: Group) {}

#[cfg(test)]
mod record {
    use super::Group;
    use std::cell::RefCell;

    /// One visit of a handler: `ignored` when the input hit the catch-all arm.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(in crate::link) struct Visit {
        pub group: Group,
        pub ignored: bool,
    }

    thread_local! {
        static VISITS: RefCell<Vec<Visit>> = const { RefCell::new(Vec::new()) };
    }

    pub(super) fn push(group: Group, ignored: bool) {
        VISITS.with(|v| v.borrow_mut().push(Visit { group, ignored }));
    }

    /// The visits since the last call.
    pub(in crate::link) fn take() -> Vec<Visit> {
        VISITS.with(|v| std::mem::take(&mut *v.borrow_mut()))
    }
}
