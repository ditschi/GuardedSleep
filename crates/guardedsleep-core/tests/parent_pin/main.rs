//! The parent pin, the closed mailboxes and the calm hints (`alpha-connection-model` task 3.4),
//! driven through two real `Link`s against the fake server of `common`.

#[path = "../common/mod.rs"]
mod common;

mod baby_name;
mod baby_proof;
mod clock;
mod mailbox_update;
mod persist;
mod pinning;
mod proof;
mod reachability;
mod support;
mod window;
