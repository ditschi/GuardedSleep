// aihealth: disable=primitive_obsession -- UniFFI facade: its parameters are the Kotlin boundary types (String, Vec<u8>, integers)
//! The phone's LAN signaling relay as a UniFFI object (`add-offline-lan` 2.1): the sans-IO
//! `guardedsleep-relay` in admission-required mode with phone-sized limits. The platform owns the
//! sockets and the clock; this object only turns frames, ticks and closes into effects.

use std::sync::{Arc, Mutex};

use chacha20::ChaCha20Rng;
use chacha20::rand_core::{Rng, SeedableRng};
use guardedsleep_core::hub::MAX_SAVED_PARENT_LINKS;
use guardedsleep_core::pairing::derive_admission_key;
use guardedsleep_relay::{Admission, ClientKey, ConnId, Entropy, Relay, RelayConfig, RelayEffect};
use zeroize::Zeroize;

/// Network connections; a phone serves a parent or two. The platform enforces this for sockets.
const MAX_NETWORK_CONNECTIONS: usize = 8;
/// Connections per peer address group.
const MAX_PER_CLIENT: usize = 4;
/// Every saved parent pairing plus one open invite (AGENTS.md section 9, multi-parent).
const MAX_ADMISSION_KEYS: usize = MAX_SAVED_PARENT_LINKS + 1;
/// The relay's total: the network's connections plus one seat per key for the baby's own link in
/// the process, so that neither side can take the other's places.
const MAX_CONNECTIONS: usize = MAX_NETWORK_CONNECTIONS + MAX_ADMISSION_KEYS;
/// Length of the seed the platform draws from its secure random source.
const SEED_LEN: usize = 32;

/// The relay's unpredictable bytes: ChaCha20 seeded once by the platform (no OS randomness here).
struct SeededEntropy(ChaCha20Rng);

impl Entropy for SeededEntropy {
    fn fill(&mut self, buf: &mut [u8]) {
        self.0.fill_bytes(buf);
    }
}

#[derive(Debug, uniffi::Error)]
pub enum LanRelayError {
    /// The seed is not 32 bytes.
    InvalidSeed,
    /// The key table is full or the PSK is empty.
    KeyRefused,
}

impl std::fmt::Display for LanRelayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LanRelayError::InvalidSeed => f.write_str("invalid seed"),
            LanRelayError::KeyRefused => f.write_str("admission key refused"),
        }
    }
}

/// What the platform does for the relay, in order. Log and TURN effects are dropped: the listener
/// logs nothing and hands out no ICE servers.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum LanRelayEffect {
    Send {
        conn: u64,
        text: String,
    },
    Ping {
        conn: u64,
    },
    Close {
        conn: u64,
        code: u16,
        reason: String,
    },
}

fn config() -> RelayConfig {
    RelayConfig {
        admission: Admission::Required,
        max_connections: MAX_CONNECTIONS,
        max_connections_per_client: MAX_PER_CLIENT,
        max_admission_keys: MAX_ADMISSION_KEYS,
        ..RelayConfig::default()
    }
}

fn translate(effects: Vec<RelayEffect>) -> Vec<LanRelayEffect> {
    effects
        .into_iter()
        .filter_map(|e| match e {
            RelayEffect::Send { conn, text } => Some(LanRelayEffect::Send { conn: conn.0, text }),
            RelayEffect::Ping { conn } => Some(LanRelayEffect::Ping { conn: conn.0 }),
            RelayEffect::Close { conn, reason } => Some(LanRelayEffect::Close {
                conn: conn.0,
                code: reason.code(),
                reason: reason.text().to_owned(),
            }),
            RelayEffect::Log { .. } | RelayEffect::IssueIceServers { .. } => None,
        })
        .collect()
}

#[derive(uniffi::Object)]
pub struct LanRelay {
    inner: Mutex<Relay<SeededEntropy>>,
}

impl LanRelay {
    fn with<T>(&self, f: impl FnOnce(&mut Relay<SeededEntropy>) -> T) -> T {
        f(&mut crate::lock_core(&self.inner, "LanRelay"))
    }
}

#[uniffi::export]
impl LanRelay {
    /// `seed` is 32 bytes from the platform's secure random source.
    #[uniffi::constructor]
    pub fn new(mut seed: Vec<u8>) -> Result<Arc<Self>, LanRelayError> {
        let arr: Result<[u8; SEED_LEN], _> = seed.as_slice().try_into();
        seed.zeroize();
        let mut arr = arr.map_err(|_| LanRelayError::InvalidSeed)?;
        let rng = ChaCha20Rng::from_seed(arr);
        arr.zeroize();
        Ok(Arc::new(Self {
            inner: Mutex::new(Relay::new(config(), SeededEntropy(rng))),
        }))
    }

    /// Admits joiners that answer with the key derived from `psk`, under the label `handle`
    /// (never on the wire). The PSK copy is wiped.
    pub fn register(&self, handle: String, mut psk: Vec<u8>) -> Result<(), LanRelayError> {
        let key = derive_admission_key(&psk);
        let empty = psk.is_empty();
        psk.zeroize();
        if empty {
            return Err(LanRelayError::KeyRefused);
        }
        self.with(|r| r.set_admission_key(&handle, key).ok())
            .ok_or(LanRelayError::KeyRefused)
    }

    /// Removes the key and returns the `Close` effects for the sockets admitted under it.
    pub fn unregister(&self, handle: String) -> Vec<LanRelayEffect> {
        translate(self.with(|r| r.remove_admission_key(&handle)))
    }

    /// `client` is an opaque hash of the peer's address (never logged) for the per-peer cap.
    pub fn on_connect(&self, conn: u64, client: u64, now_ms: u64) -> Vec<LanRelayEffect> {
        translate(self.with(|r| r.on_connect(ConnId(conn), ClientKey(u128::from(client)), now_ms)))
    }

    pub fn on_frame(&self, conn: u64, text: String, now_ms: u64) -> Vec<LanRelayEffect> {
        translate(self.with(|r| r.on_frame(ConnId(conn), text.as_bytes(), now_ms)))
    }

    /// True once the relay itself has admitted `conn` (a verified admit on this relay).
    pub fn is_admitted(&self, conn: u64) -> bool {
        self.with(|r| r.is_admitted(ConnId(conn)))
    }

    pub fn on_pong(&self, conn: u64) {
        self.with(|r| r.on_pong(ConnId(conn)));
    }

    pub fn on_close(&self, conn: u64) -> Vec<LanRelayEffect> {
        translate(self.with(|r| r.on_close(ConnId(conn))))
    }

    /// Call about once a second with a monotonic clock.
    pub fn on_tick(&self, now_ms: u64) -> Vec<LanRelayEffect> {
        translate(self.with(|r| r.on_tick(now_ms)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guardedsleep_core::pairing::{AdmissionChallenge, admission_mac};
    use guardedsleep_core::protocol::{Role, encode_admit};

    const PSK: [u8; 32] = [7; 32];

    fn relay() -> Arc<LanRelay> {
        LanRelay::new(vec![1; 32]).unwrap()
    }

    fn challenge_nonce(effects: &[LanRelayEffect]) -> String {
        let text = effects
            .iter()
            .find_map(|e| match e {
                LanRelayEffect::Send { text, .. } => Some(text.clone()),
                _ => None,
            })
            .unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["type"], "challenge");
        v["nonce"].as_str().unwrap().to_owned()
    }

    #[test]
    fn every_saved_pairing_and_an_invite_fit_one_more_key_does_not() {
        let r = relay();
        let fits = u8::try_from(MAX_SAVED_PARENT_LINKS + 1).unwrap();
        for i in 0..fits {
            r.register(format!("h{i}"), vec![i + 1; 32]).unwrap();
        }
        assert!(matches!(
            r.register("one-more".into(), vec![99; 32]),
            Err(LanRelayError::KeyRefused)
        ));
    }

    #[test]
    fn a_seat_per_key_fits_beside_the_eight_network_connections() {
        let r = relay();
        let seats = u64::try_from(8 + MAX_SAVED_PARENT_LINKS + 1).unwrap();
        for c in 1..=seats {
            let out = r.on_connect(c, c, 0);
            assert!(!closes(&out, c), "connection {c} of {seats} refused");
        }
        assert!(closes(&r.on_connect(seats + 1, seats + 1, 0), seats + 1));
    }

    fn closes(effects: &[LanRelayEffect], id: u64) -> bool {
        effects
            .iter()
            .any(|e| matches!(e, LanRelayEffect::Close { conn, .. } if *conn == id))
    }

    #[test]
    fn a_wrong_seed_length_is_refused() {
        assert!(matches!(
            LanRelay::new(vec![0; 5]),
            Err(LanRelayError::InvalidSeed)
        ));
    }

    #[test]
    fn an_unpaired_joiner_is_challenged_and_closed_after_five_seconds() {
        let r = relay();
        let first = r.on_connect(1, 1, 0);
        challenge_nonce(&first);
        assert!(r.on_tick(4_000).is_empty());
        let closed = r.on_tick(5_000);
        assert!(
            closed.iter().any(|e| matches!(
                e,
                LanRelayEffect::Close {
                    conn: 1,
                    code: 1008,
                    ..
                }
            )),
            "{closed:?}"
        );
    }

    /// A joiner that answers the challenge of connection 1 with the admission key of `psk`.
    fn join_with(r: &LanRelay, psk: [u8; 32]) -> Vec<LanRelayEffect> {
        let nonce = challenge_nonce(&r.on_connect(1, 1, 0));
        let challenge = AdmissionChallenge {
            nonce: &nonce,
            role: Role::Parent,
        };
        let mac = admission_mac(&derive_admission_key(&psk), &challenge).unwrap();
        r.on_frame(1, encode_admit(Role::Parent, &mac), 100)
    }

    #[test]
    fn a_joiner_with_the_pairings_key_is_admitted() {
        let r = relay();
        r.register("h".into(), PSK.to_vec()).unwrap();
        let out = join_with(&r, PSK);
        assert!(
            out.iter().any(
                |e| matches!(e, LanRelayEffect::Send { text, .. } if text.contains("welcome"))
            ),
            "{out:?}"
        );
        assert!(
            !out.iter()
                .any(|e| matches!(e, LanRelayEffect::Close { .. }))
        );
        assert!(
            r.on_tick(9_000)
                .iter()
                .all(|e| !matches!(e, LanRelayEffect::Close { .. }))
        );
    }

    #[test]
    fn a_joiner_with_another_key_is_refused() {
        let r = relay();
        r.register("h".into(), PSK.to_vec()).unwrap();
        let out = join_with(&r, [8; 32]);
        assert!(
            out.iter()
                .any(|e| matches!(e, LanRelayEffect::Close { .. })),
            "{out:?}"
        );
    }

    #[test]
    fn the_fifth_connection_of_one_peer_is_refused() {
        let r = relay();
        for c in 1..=4 {
            assert!(!r.on_connect(c, 9, 0).is_empty());
        }
        let out = r.on_connect(5, 9, 0);
        assert!(
            out.iter()
                .any(|e| matches!(e, LanRelayEffect::Close { conn: 5, .. }))
        );
    }

    #[test]
    fn removing_a_pairings_key_closes_the_sockets_admitted_under_it() {
        let r = relay();
        r.register("h".into(), PSK.to_vec()).unwrap();
        join_with(&r, PSK);
        let out = r.unregister("h".into());
        assert!(
            out.iter()
                .any(|e| matches!(e, LanRelayEffect::Close { conn: 1, .. })),
            "{out:?}"
        );
    }
}
