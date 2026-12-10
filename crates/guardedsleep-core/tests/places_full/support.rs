//! Helpers of the `places_full` tests. The tag is computed here from the written formula,
//! independently of the core: `HMAC-SHA256(HKDF(secret, info), info || "|" || fp_baby || fp_parent)`.

use crate::common::*;
use guardedsleep_core::link::{LinkConfig, LinkEvent};
use guardedsleep_core::pairing::ParentSecret;
use guardedsleep_core::protocol::Role;
use hkdf::Hkdf;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// The cause key a parent records when a baby that had a place for it earlier says "full".
/// RED-ASSUMPTION: the brief names no key; 4.2 may rename it, and the test constant follows.
pub const CAUSE_KEY: &str = "places_full";

pub const SECRET: [u8; 32] = [0x33; 32];

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0))
        .collect()
}

/// The tag over `fp_baby || fp_parent` (plain hex digests as the world reports them).
pub fn tag(secret: &[u8], fp_baby: &str, fp_parent: &str) -> String {
    let info = b"gs-places-full/1";
    let mut key = [0u8; 32];
    assert!(
        Hkdf::<Sha256>::new(None, secret)
            .expand(info, &mut key)
            .is_ok()
    );
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).unwrap_or_else(|_| unreachable!());
    mac.update(b"gs-places-full/1|");
    mac.update(&unhex(fp_baby));
    mac.update(&unhex(fp_parent));
    mac.finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn message(mac: &str) -> String {
    format!(r#"{{"type":"places_full","v":3,"mac":"{mac}"}}"#)
}

/// A `places_full` the baby would send on the live attempt, tagged with `secret`.
pub fn honest(w: &World, secret: &[u8]) -> String {
    let (baby, parent) = (w.live_fp(BABY), w.live_fp(PARENT));
    message(&tag(
        secret,
        &baby.unwrap_or_default(),
        &parent.unwrap_or_default(),
    ))
}

pub fn places_full_events(w: &World, n: usize) -> usize {
    w.count_events(n, 0, |e| matches!(e, LinkEvent::PlacesFull))
}

pub fn cleared(w: &World, n: usize) -> usize {
    let key = format!("cleared:{n}");
    w.order.iter().filter(|x| **x == key).count()
}

pub fn persisted(w: &World, n: usize) -> usize {
    let key = format!("persisted:{n}");
    w.order.iter().filter(|x| **x == key).count()
}

fn pinned_pair_cfg(role: Role, resumed: bool) -> LinkConfig {
    let mut c = cfg(role, &PSK_A);
    c.pinned_parent = Some(ParentSecret {
        bytes: SECRET.to_vec(),
    });
    c.paired_before = true;
    c.connected_since_start = resumed && role == Role::Parent;
    c
}

/// A pinned pairing in which the baby never sends its proof, so the parent waits for it with a
/// live attempt: the state in which a parent can receive `places_full`. `resumed` is a parent
/// whose platform resumed it from a run that had connected (mum), otherwise a new one (grandma).
pub fn waiting_parent(resumed: bool) -> World {
    let mut w = World::empty();
    w.add_node(pinned_pair_cfg(Role::Baby, resumed));
    w.add_node(pinned_pair_cfg(Role::Parent, resumed));
    w.nodes[BABY].baby_proof = ProofFault::Withhold;
    w.start(BABY, 1);
    w.start(PARENT, 2);
    w.advance_by(2_000, 50);
    assert!(
        w.live_fp(BABY).is_some() && w.live_fp(PARENT).is_some(),
        "both sides have a live attempt"
    );
    w
}

/// A waiting parent (see [`waiting_parent`]) that receives the baby's honest `places_full`.
pub fn told_places_full(resumed: bool) -> World {
    let mut w = waiting_parent(resumed);
    let text = honest(&w, &SECRET);
    w.inject_data(PARENT, &text);
    w
}

/// A first pairing in which the baby never acknowledges the pin, run until the parent holds the
/// secret it generated. Returns the world and that secret.
pub fn unacknowledged_first_pin() -> (World, Vec<u8>) {
    let mut w = World::empty();
    w.add_node(cfg(Role::Baby, &PSK_A));
    w.add_node(cfg(Role::Parent, &PSK_A));
    w.nodes[BABY].drop_pin_ack = true;
    w.start(BABY, 1);
    w.start(PARENT, 2);
    for _ in 0..200 {
        if pinned_secret(&w).is_some() {
            break;
        }
        w.advance_by(50, 50);
    }
    let secret = pinned_secret(&w).unwrap_or_default();
    (w, secret)
}

pub fn pinned_secret(w: &World) -> Option<Vec<u8>> {
    w.nodes[PARENT].events.iter().find_map(|e| match e {
        LinkEvent::ParentPinned { secret, .. } => Some(secret.bytes.clone()),
        _ => None,
    })
}

/// The baby's `places_full` reaches a parent that is still waiting for the pin acknowledgement.
pub fn refused_first_pin() -> (World, Vec<u8>) {
    let (mut w, secret) = unacknowledged_first_pin();
    let text = honest(&w, &secret);
    w.inject_data(PARENT, &text);
    (w, secret)
}
