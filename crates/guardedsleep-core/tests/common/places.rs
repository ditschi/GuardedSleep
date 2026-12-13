//! Helpers shared by the `places_full` and `places_removed` tests. The tag is computed here from
//! the written formula, independently of the core: `HMAC-SHA256(HKDF(secret, "gs-places-full/1"),
//! "gs-places-full/1|" || fp_baby || fp_parent [|| outcome])`, outcome `0x01` for removed and no
//! byte for places full.

use super::*;
use guardedsleep_core::pairing::ParentSecret;
use hkdf::Hkdf;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

pub const SECRET: [u8; 32] = [0x33; 32];

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap_or(0))
        .collect()
}

/// The tag over `fp_baby || fp_parent || outcome` (`None`: the places-full input without a byte).
pub fn tag(secret: &[u8], fp_baby: &str, fp_parent: &str, outcome: Option<u8>) -> String {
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
    if let Some(byte) = outcome {
        mac.update(&[byte]);
    }
    mac.finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn message(kind: &str, mac: &str) -> String {
    format!(r#"{{"type":"{kind}","v":3,"mac":"{mac}"}}"#)
}

/// A notice of `kind` tagged with `secret` and `outcome` for the live attempt.
pub fn notice(w: &World, kind: &str, secret: &[u8], outcome: Option<u8>) -> String {
    let (baby, parent) = (w.live_fp(BABY), w.live_fp(PARENT));
    message(
        kind,
        &tag(
            secret,
            &baby.unwrap_or_default(),
            &parent.unwrap_or_default(),
            outcome,
        ),
    )
}

pub fn cleared(w: &World, n: usize) -> usize {
    let key = format!("cleared:{n}");
    w.order.iter().filter(|x| **x == key).count()
}

/// A pinned pairing; `removed_at_s` makes the baby side a tombstone. `connected` is a parent that
/// was connected since its start (its platform resumed it from a run that had connected).
pub fn pinned_cfg(role: Role, connected: bool, removed_at_s: Option<u64>) -> LinkConfig {
    let mut c = cfg(role, &PSK_A);
    c.pinned_parent = Some(ParentSecret {
        bytes: SECRET.to_vec(),
    });
    c.paired_before = true;
    c.connected_since_start = connected && role == Role::Parent;
    if role == Role::Baby {
        c.removed_at_s = removed_at_s;
    }
    c
}

/// A pinned pairing in which the baby never sends its proof, so the parent waits for it with a
/// live attempt: the state in which a parent can receive a notice.
pub fn waiting_parent(connected: bool) -> World {
    let mut w = World::empty();
    w.add_node(pinned_cfg(Role::Baby, connected, None));
    w.add_node(pinned_cfg(Role::Parent, connected, None));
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

/// Both sides start over, so the new attempt has new certificates, and the baby again withholds
/// its proof.
pub fn restart_with_new_attempt(w: &mut World) {
    w.restart(BABY, 11);
    w.restart(PARENT, 12);
    w.nodes[BABY].baby_proof = ProofFault::Withhold;
    for _ in 0..180 {
        if w.live_fp(PARENT).is_some() && w.live_fp(BABY).is_some() {
            break;
        }
        w.advance_by(50, 50);
    }
    assert!(w.live_fp(PARENT).is_some() && w.live_fp(BABY).is_some());
}
