//! Glue between the sans-IO relay and the sockets: one lock around the relay and the per-socket
//! outboxes, so the effects of one call reach a socket in the order the relay produced them.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use guardedsleep_core::pairing::AdmissionKey;
use guardedsleep_relay::{
    Admission, ClientKey, CloseReason, ConnId, Entropy, Relay, RelayConfig, RelayEffect, UtcDay,
};
use tokio::sync::mpsc;

use crate::count;
use crate::turn::{CredentialId, TurnIssuer, UnixSeconds};

/// Messages queued per socket before it counts as stalled and is dropped.
const OUTBOX: usize = 256;

#[derive(Debug)]
pub enum Out {
    Text(String),
    Ping,
    Close(CloseReason),
}

/// Randomness from the operating system. A failing OS generator is not recoverable: nonces and ids
/// must be unpredictable, so the process stops rather than continue with weak ones.
pub struct OsEntropy;

impl Entropy for OsEntropy {
    fn fill(&mut self, buf: &mut [u8]) {
        if getrandom::fill(buf).is_err() {
            std::process::abort();
        }
    }
}

struct Inner {
    relay: Relay<OsEntropy>,
    outboxes: HashMap<ConnId, mpsc::Sender<Out>>,
}

pub struct Hub {
    inner: Mutex<Inner>,
    next_id: AtomicU64,
    start: Instant,
    log_events: bool,
    /// Whether the relay is told the day, which turns its daily count of pairings on.
    count_pairings: bool,
    /// Signs the credentials the relay asks for; `None` when TURN is not configured.
    turn: Option<TurnIssuer>,
}

/// The wall clock; `None` when it is set before 1970.
fn unix_now() -> Option<UnixSeconds> {
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    Some(UnixSeconds(since_epoch.as_secs()))
}

/// The running UTC day.
fn today() -> Option<UtcDay> {
    unix_now().map(|now| UtcDay(now.0 / 86_400))
}

/// Opaque key of a client address for every per-address limit (rates, connection and TURN
/// credential caps): the IPv4 address, or the /64 prefix of an IPv6 address, because one customer
/// holds a whole /64 and /128 keys would let it bypass the caps. IPv4-mapped IPv6 addresses count
/// as IPv4. The relay never logs it.
pub fn client_key(ip: IpAddr) -> ClientKey {
    let v6 = match ip {
        IpAddr::V4(a) => a.to_ipv6_mapped(),
        IpAddr::V6(a) => a,
    };
    if v6.to_ipv4_mapped().is_some() {
        ClientKey(u128::from(v6))
    } else {
        ClientKey(u128::from(v6) & !u128::from(u64::MAX))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum KeyError {
    /// The relay holds a different key under this handle; remove it first.
    Conflict,
    /// The relay holds as many pairings as it allows.
    Full,
}

impl Hub {
    pub fn new(cfg: RelayConfig, log_events: bool, turn: Option<TurnIssuer>) -> Self {
        Self {
            inner: Mutex::new(Inner {
                relay: Relay::new(cfg, OsEntropy),
                outboxes: HashMap::new(),
            }),
            next_id: AtomicU64::new(1),
            start: Instant::now(),
            log_events,
            count_pairings: false,
            turn,
        }
    }

    /// Turns the daily pairing count on; without it the relay is never told a day.
    pub fn counting_pairings(mut self, on: bool) -> Self {
        self.count_pairings = on;
        self
    }

    /// Tells the relay which UTC day it is and returns the count line of a day that just ended.
    pub fn tick_at(&self, day: UtcDay) -> Option<String> {
        if !self.count_pairings {
            return None;
        }
        let total = self.lock().relay.roll_day(day);
        total.map(|t| count::line(&t))
    }

    fn now(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        // A poisoned lock means a panic mid-update; the relay state cannot be trusted any more.
        self.inner.lock().unwrap_or_else(|_| std::process::abort())
    }

    pub fn admission(&self) -> Admission {
        self.lock().relay.admission()
    }

    pub fn connect(&self, ip: IpAddr) -> (ConnId, mpsc::Receiver<Out>) {
        let id = ConnId(self.next_id.fetch_add(1, Ordering::Relaxed));
        let (tx, rx) = mpsc::channel(OUTBOX);
        let mut g = self.lock();
        g.outboxes.insert(id, tx);
        let key = client_key(ip);
        let fx = g.relay.on_connect_in_net(id, key, key, self.now());
        self.dispatch(&mut g, fx);
        (id, rx)
    }

    pub fn frame(&self, id: ConnId, bytes: &[u8]) {
        let mut g = self.lock();
        let fx = g.relay.on_frame(id, bytes, self.now());
        self.dispatch(&mut g, fx);
    }

    pub fn pong(&self, id: ConnId) {
        self.lock().relay.on_pong(id);
    }

    pub fn closed(&self, id: ConnId) {
        let mut g = self.lock();
        g.outboxes.remove(&id);
        let fx = g.relay.on_close(id);
        self.dispatch(&mut g, fx);
    }

    pub fn tick(&self) {
        // The day before the clock, so that the relay's tick already counts into the new day. A
        // clock before 1970 has no day; the relay keeps the one it has.
        if let Some(line) = today().and_then(|day| self.tick_at(day)) {
            // Not an event: the operator asked for it with its own switch.
            eprintln!("{line}");
        }
        let mut g = self.lock();
        let fx = g.relay.on_tick(self.now());
        self.dispatch(&mut g, fx);
    }

    /// Registers the admission key of a pairing under a handle. The same key again is accepted; a
    /// different key under a known handle is refused until the handle is removed.
    pub fn set_admission_key(&self, handle: &str, key: AdmissionKey) -> Result<(), KeyError> {
        let mut g = self.lock();
        if g.relay.admission_key_matches(handle, &key) == Some(false) {
            return Err(KeyError::Conflict);
        }
        g.relay
            .set_admission_key(handle, key)
            .map_err(|_| KeyError::Full)
    }

    pub fn remove_admission_key(&self, handle: &str) {
        let mut g = self.lock();
        let effects = g.relay.remove_admission_key(handle);
        self.dispatch(&mut g, effects);
    }

    /// Performs relay effects. A socket whose outbox is full is dropped like a closed one, which
    /// can produce further effects (the member list of its room), hence the loop.
    fn dispatch(&self, g: &mut Inner, mut effects: Vec<RelayEffect>) {
        while !effects.is_empty() {
            let mut stalled = Vec::new();
            for effect in effects {
                self.perform(g, effect, &mut stalled);
            }
            effects = Self::drop_stalled(g, stalled);
        }
    }

    fn perform(&self, g: &mut Inner, effect: RelayEffect, stalled: &mut Vec<ConnId>) {
        match effect {
            RelayEffect::Send { conn, text } => self.try_queue(g, conn, Out::Text(text), stalled),
            RelayEffect::Ping { conn } => self.try_queue(g, conn, Out::Ping, stalled),
            RelayEffect::Close { conn, reason } => {
                self.try_queue(g, conn, Out::Close(reason), stalled);
                g.outboxes.remove(&conn);
            }
            RelayEffect::IssueIceServers { conn } => {
                if let Some(text) = self.ice_frame() {
                    self.try_queue(g, conn, Out::Text(text), stalled);
                }
            }
            RelayEffect::Log { event } => {
                if self.log_events {
                    eprintln!("relay: {event}");
                }
            }
        }
    }

    /// Closes the stalled sockets in the relay and returns what that caused.
    fn drop_stalled(g: &mut Inner, stalled: Vec<ConnId>) -> Vec<RelayEffect> {
        let mut effects = Vec::new();
        for conn in stalled {
            g.outboxes.remove(&conn);
            effects.extend(g.relay.on_close(conn));
        }
        effects
    }

    /// One signed `ice_servers` frame with a fresh random id. A failing clock or generator just
    /// means no TURN credential this time; the room works without it.
    fn ice_frame(&self) -> Option<String> {
        let issuer = self.turn.as_ref()?;
        let now = unix_now()?;
        let mut id = [0u8; 16];
        getrandom::fill(&mut id).ok()?;
        issuer.frame(now, CredentialId(id))
    }

    fn try_queue(&self, g: &mut Inner, conn: ConnId, out: Out, stalled: &mut Vec<ConnId>) {
        if let Some(tx) = g.outboxes.get(&conn)
            && tx.try_send(out).is_err()
        {
            stalled.push(conn);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv6_addresses_of_one_slash_64_share_a_client_key_and_ipv4_stays_exact() {
        let a: IpAddr = "2001:db8:1:2::1".parse().unwrap();
        let b: IpAddr = "2001:db8:1:2:ffff::9".parse().unwrap();
        let c: IpAddr = "2001:db8:1:3::1".parse().unwrap();
        assert_eq!(client_key(a), client_key(b));
        assert_ne!(client_key(a), client_key(c));
        let v4: IpAddr = "192.0.2.7".parse().unwrap();
        let v4b: IpAddr = "192.0.2.8".parse().unwrap();
        assert_ne!(client_key(v4), client_key(v4b));
        let mapped: IpAddr = "::ffff:192.0.2.7".parse().unwrap();
        assert_eq!(client_key(v4), client_key(mapped));
    }

    #[test]
    fn today_is_the_utc_day_the_clock_is_in() {
        let UtcDay(day) = today().unwrap();
        let UnixSeconds(now) = unix_now().unwrap();
        // One day of slack in case midnight falls between the two readings.
        let start = day * 86_400;
        assert!(
            (start..start + 2 * 86_400).contains(&now),
            "day {day}, clock {now}"
        );
    }
}
