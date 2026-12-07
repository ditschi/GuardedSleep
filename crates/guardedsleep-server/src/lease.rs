//! The page lease of the loopback admission API (`add-offline-lan`, "Page lease"): a registered
//! key is held by a page that renews it with the idempotent `PUT /admission/<handle>`. A key not
//! renewed for [`LeaseConfig::ttl`] is dropped like a `DELETE`, so a tab that died without cleanup
//! cannot keep the LAN port open. The timer lives only here; nothing goes on the LAN wire.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Source of "now"; tests replace it so they advance time without sleeping.
#[derive(Clone)]
pub struct LeaseClock(Arc<dyn Fn() -> Instant + Send + Sync>);

impl LeaseClock {
    pub fn new(now: impl Fn() -> Instant + Send + Sync + 'static) -> Self {
        Self(Arc::new(now))
    }

    fn now(&self) -> Instant {
        (self.0)()
    }
}

impl fmt::Debug for LeaseClock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LeaseClock")
    }
}

/// Lease timing. The default (30 s lifetime, swept every 5 s, real clock) is the specified
/// behaviour; only tests change it.
#[derive(Debug, Clone)]
pub struct LeaseConfig {
    pub ttl: Duration,
    pub sweep: Duration,
    pub clock: LeaseClock,
}

impl Default for LeaseConfig {
    fn default() -> Self {
        Self {
            ttl: Duration::from_secs(30),
            sweep: Duration::from_secs(5),
            clock: LeaseClock::new(Instant::now),
        }
    }
}

/// When each handle's lease was last renewed.
pub(crate) struct Leases {
    cfg: LeaseConfig,
    renewed: Mutex<HashMap<String, Instant>>,
}

impl Leases {
    pub(crate) fn new(cfg: LeaseConfig) -> Self {
        Self {
            cfg,
            renewed: Mutex::new(HashMap::new()),
        }
    }

    pub(crate) fn sweep_interval(&self) -> Duration {
        self.cfg.sweep
    }

    /// Starts or renews the lease of `handle`.
    pub(crate) fn renew(&self, handle: &str) {
        let now = self.cfg.clock.now();
        if let Ok(mut m) = self.renewed.lock() {
            m.insert(handle.to_owned(), now);
        }
    }

    /// Whether no handle holds a lease: the LAN port is needed exactly while this is false.
    pub(crate) fn is_empty(&self) -> bool {
        self.renewed.lock().map_or(true, |m| m.is_empty())
    }

    /// Forgets every handle (server shutdown).
    pub(crate) fn clear(&self) {
        if let Ok(mut m) = self.renewed.lock() {
            m.clear();
        }
    }

    /// The key is gone by `DELETE` or shutdown; nothing is left to expire.
    pub(crate) fn release(&self, handle: &str) {
        if let Ok(mut m) = self.renewed.lock() {
            m.remove(handle);
        }
    }

    /// Takes the handles whose lease ran out and forgets them; the caller drops their keys.
    pub(crate) fn take_expired(&self) -> Vec<String> {
        let now = self.cfg.clock.now();
        let Ok(mut m) = self.renewed.lock() else {
            return Vec::new();
        };
        let ttl = self.cfg.ttl;
        let expired: Vec<String> = m
            .iter()
            .filter(|(_, at)| now.saturating_duration_since(**at) >= ttl)
            .map(|(h, _)| h.clone())
            .collect();
        for h in &expired {
            m.remove(h);
        }
        expired
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A leases table on a clock the test moves by hand.
    fn manual() -> (Leases, Arc<Mutex<Instant>>) {
        let now = Arc::new(Mutex::new(Instant::now()));
        let source = now.clone();
        let clock = LeaseClock::new(move || *source.lock().unwrap());
        let cfg = LeaseConfig {
            clock,
            ..LeaseConfig::default()
        };
        (Leases::new(cfg), now)
    }

    fn advance(now: &Mutex<Instant>, by: Duration) {
        *now.lock().unwrap() += by;
    }

    #[test]
    fn a_lease_expires_after_30_seconds_without_renewal() {
        let (leases, now) = manual();
        leases.renew("a");
        advance(&now, Duration::from_secs(29));
        assert!(leases.take_expired().is_empty());
        advance(&now, Duration::from_secs(1));
        assert_eq!(leases.take_expired(), vec!["a".to_owned()]);
        assert!(leases.take_expired().is_empty(), "taken once");
    }

    #[test]
    fn renewal_restarts_the_30_seconds() {
        let (leases, now) = manual();
        leases.renew("a");
        advance(&now, Duration::from_secs(20));
        leases.renew("a");
        advance(&now, Duration::from_secs(20));
        assert!(leases.take_expired().is_empty());
    }

    #[test]
    fn the_table_is_empty_exactly_while_no_handle_holds_a_lease() {
        let (leases, now) = manual();
        assert!(leases.is_empty());
        leases.renew("a");
        assert!(!leases.is_empty());
        leases.release("a");
        assert!(leases.is_empty());
        leases.renew("b");
        advance(&now, Duration::from_secs(30));
        assert_eq!(leases.take_expired(), vec!["b".to_owned()]);
        assert!(leases.is_empty(), "the last expiry empties it too");
        leases.renew("c");
        leases.clear();
        assert!(leases.is_empty());
    }

    #[test]
    fn a_released_handle_never_expires_and_others_are_independent() {
        let (leases, now) = manual();
        leases.renew("a");
        leases.renew("b");
        leases.release("a");
        advance(&now, Duration::from_secs(31));
        assert_eq!(leases.take_expired(), vec!["b".to_owned()]);
    }
}
