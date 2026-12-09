//! Helpers of the parent pin tests.

use crate::common::*;
use guardedsleep_core::link::{LinkConfig, LinkEvent};
use guardedsleep_core::pairing::ParentSecret;
use guardedsleep_core::protocol::Role;

/// A baby and a parent whose device name is `name`.
pub fn named_pair(name: &str) -> World {
    let mut w = World::empty();
    w.add_node(cfg(Role::Baby, &PSK_A));
    let mut parent: LinkConfig = cfg(Role::Parent, &PSK_A);
    parent.device_name = name.to_owned();
    w.add_node(parent);
    w
}

/// The config of a device that holds a pinned parent secret.
pub fn pinned_cfg(role: Role) -> LinkConfig {
    let mut c = cfg(role, &PSK_A);
    c.pinned_parent = Some(ParentSecret {
        bytes: vec![0x33; 32],
    });
    c
}

/// The distinct secrets a node was told to persist. `ParentPinned` repeats with every resend
/// while unacknowledged and once more on the acknowledgement; the secret is the same each time.
pub fn pinned(w: &World, n: usize) -> Vec<ParentSecret> {
    let mut out: Vec<ParentSecret> = Vec::new();
    for e in &w.nodes[n].events {
        if let LinkEvent::ParentPinned { secret, .. } = e
            && out.last() != Some(secret)
        {
            out.push(secret.clone());
        }
    }
    out
}

pub fn names(w: &World, n: usize, mark: usize) -> Vec<String> {
    w.events_since(n, mark)
        .iter()
        .filter_map(|e| match e {
            LinkEvent::ParentConnected { name } => Some(name.as_str().to_owned()),
            _ => None,
        })
        .collect()
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn is_unknown_parent_warning(e: &LinkEvent) -> bool {
    matches!(e, LinkEvent::SecurityWarning { key } if key == "unknown_parent_attempt")
}
