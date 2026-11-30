//! Shared test support: the in-memory `World` of `Link`s against a fake signaling server and a
//! fake WebRTC stack, and the fixtures every integration test starts from.
#![allow(dead_code)]

mod events;
mod scenario;
mod world;

use guardedsleep_core::invite::InviteMailbox;
use guardedsleep_core::link::LinkConfig;
use guardedsleep_core::mailbox::MailboxKind;
use guardedsleep_core::pairing::encode_psk;
use guardedsleep_core::protocol::{DeviceStatus, Role};

#[allow(unused_imports)]
pub use events::*;
#[allow(unused_imports)]
pub use guardedsleep_core::testing::{
    HERE, SealedPeer, decode_message, handshake, signal_frame, signals_in,
};
#[allow(unused_imports)]
pub use scenario::{loud, noise_alerts, quiet, snooze_for};
#[allow(unused_imports)]
pub use world::{Dtls, Impostor, Node, ProofFault, World};

/// `AB:CD:...` upper-case colon form of a plain hex fingerprint, as SDPs and WebRTC stats show it.
pub fn colon_fp(fp: &str) -> String {
    let pairs: Vec<&str> = fp.as_bytes().chunks(2).map(pair_str).collect();
    pairs.join(":").to_uppercase()
}

fn pair_str(pair: &[u8]) -> &str {
    std::str::from_utf8(pair).expect("a hex fingerprint is ASCII")
}

pub const PSK_A: [u8; 32] = [7; 32];
pub const PSK_B: [u8; 32] = [9; 32];

pub const BABY: usize = 0;
pub const PARENT: usize = 1;

/// A distinct seed per role, so the two devices never draw the same session or nonce.
pub fn cfg(role: Role, psk: &[u8]) -> LinkConfig {
    let seed_byte = match role {
        Role::Baby => 5u8,
        Role::Parent => 6u8,
    };
    let mut c = LinkConfig::with_defaults(role, encode_psk(psk), &[seed_byte; 32]);
    c.mailboxes = vec![InviteMailbox {
        kind: MailboxKind::Relay,
        url: "wss://relay.test".into(),
    }];
    c.noise_threshold = 0.2;
    c.noise_hold_ms = 300;
    c
}

pub fn ok_status() -> DeviceStatus {
    DeviceStatus::default()
}
