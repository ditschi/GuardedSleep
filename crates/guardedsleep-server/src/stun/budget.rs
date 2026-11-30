//! The answer budget: how many Binding requests the responder answers, so it stays useless as a
//! traffic amplifier.

use std::net::IpAddr;

use guardedsleep_relay::{Millis, RateLimiter};

/// Distinct client addresses tracked by the rate limiter; spoofed sources cannot grow it further.
const MAX_TRACKED_ADDRESSES: usize = 65_536;
/// Answers per minute across all clients (20 000 per second), a cap on the total STUN output.
const GLOBAL_RATE_PER_MIN: u32 = 20_000 * 60;

/// The three limits of an [`AnswerBudget`].
#[derive(Debug, Clone, Copy)]
pub struct BudgetLimits {
    pub per_address_per_min: u32,
    pub max_addresses: usize,
    pub global_per_min: u32,
}

/// Admission of one request to the answer budget: a per-address bucket plus a global one. Unknown
/// addresses beyond the tracking cap are pruned first, so spoofed sources cannot lock real
/// clients out of the table.
pub struct AnswerBudget {
    per_address: RateLimiter<IpAddr>,
    max_addresses: usize,
    global: RateLimiter<()>,
}

impl AnswerBudget {
    pub fn new(rate_per_min: u32) -> Self {
        Self::with_limits(BudgetLimits {
            per_address_per_min: rate_per_min,
            max_addresses: MAX_TRACKED_ADDRESSES,
            global_per_min: GLOBAL_RATE_PER_MIN,
        })
    }

    pub fn with_limits(limits: BudgetLimits) -> Self {
        Self {
            per_address: RateLimiter::new(limits.per_address_per_min)
                .with_max_keys(limits.max_addresses),
            max_addresses: limits.max_addresses,
            global: RateLimiter::new(limits.global_per_min),
        }
    }

    pub fn tracked(&self) -> usize {
        self.per_address.len()
    }

    pub fn prune(&mut self, now: Millis) {
        self.per_address.prune(now);
    }

    /// `true` when the address may be answered now.
    pub fn take(&mut self, ip: IpAddr, now: Millis) -> bool {
        if self.per_address.len() >= self.max_addresses {
            self.per_address.prune(now);
        }
        self.per_address.take(ip, now) && self.global.take((), now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_per_address_limit_stops_answers() {
        let mut b = AnswerBudget::new(2);
        let ip: IpAddr = "192.0.2.1".parse().unwrap();
        assert!(b.take(ip, 0));
        assert!(b.take(ip, 0));
        assert!(!b.take(ip, 0));
        assert!(b.take("192.0.2.2".parse().unwrap(), 0));
    }

    #[test]
    fn a_full_address_table_is_pruned_instead_of_locking_new_clients_out() {
        let mut b = AnswerBudget::with_limits(BudgetLimits {
            per_address_per_min: 1,
            max_addresses: 2,
            global_per_min: u32::MAX,
        });
        let ips: Vec<IpAddr> = (1..=3)
            .map(|i| format!("192.0.2.{i}").parse().unwrap())
            .collect();
        assert!(b.take(ips[0], 0));
        assert!(b.take(ips[1], 0));
        assert_eq!(b.tracked(), 2);
        assert!(
            b.take(ips[2], 0),
            "table full of live entries: the limiter evicts one instead of refusing"
        );
        assert_eq!(b.tracked(), 2, "the table stays bounded");
        // A minute later the old buckets are full again; the third address is answered at once,
        // without waiting for the periodic prune.
        assert!(b.take(ips[2], 60_000));
        assert_eq!(b.tracked(), 1);
    }

    #[test]
    fn the_global_limit_caps_total_output() {
        let mut b = AnswerBudget::with_limits(BudgetLimits {
            per_address_per_min: 60,
            max_addresses: 100,
            global_per_min: 3,
        });
        let answered = (1..=10)
            .filter(|i| b.take(format!("192.0.2.{i}").parse().unwrap(), 0))
            .count();
        assert_eq!(answered, 3);
    }
}
