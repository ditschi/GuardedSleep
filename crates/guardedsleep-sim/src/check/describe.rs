//! The one-line text of an assertion.

use crate::scenario::Assertion;

pub fn describe(a: &Assertion) -> String {
    if let Some(n) = &a.note {
        return format!("{}: {n}", a.peer);
    }
    let mut parts = vec![a.peer.clone()];
    for (k, v) in [
        ("event", a.event.as_deref()),
        ("never", a.never.as_deref()),
        ("state", a.state.as_deref()),
        ("sent_signal", a.sent_signal.as_deref()),
        ("same_event_as", a.same_event_as.as_deref()),
    ] {
        if let Some(v) = v {
            parts.push(format!("{k}={v}"));
        }
    }
    if let Some(l) = a.max_level {
        parts.push(format!("max_level<={l}"));
    }
    if let Some(l) = a.reaches_level {
        parts.push(format!("reaches_level>={l}"));
    }
    if let Some(w) = &a.where_ {
        parts.push(format!("where={w}"));
    }
    if let Some(w) = a.within_ms {
        parts.push(format!("within={w:?}"));
    }
    if let Some(t) = a.at_ms {
        parts.push(format!("at={t}"));
    }
    parts.join(" ")
}
