//! Bookkeeping of TURN credentials that are still valid at the TURN server. The relay holds no
//! secret for them: it only counts them per address group and schedules the renewal.

use std::collections::HashMap;

use super::ids::{ClientKey, ConnId, Millis};

/// Lifetime and cap of the credentials the platform signs.
#[derive(Debug, Clone, Copy)]
pub(super) struct TurnPolicy {
    pub(super) ttl_ms: Millis,
    pub(super) max_live_per_addr: usize,
}

impl TurnPolicy {
    /// Half the lifetime, at least one millisecond.
    pub(super) fn renew_after(self) -> Millis {
        (self.ttl_ms / 2).max(1)
    }
}

/// The member a credential goes to and the address group it counts against.
#[derive(Debug, Clone, Copy)]
pub(super) struct Holder {
    pub(super) net: ClientKey,
    pub(super) conn: ConnId,
}

/// One credential that is still valid at the TURN server. It outlives its connection (`conn` is
/// then `None`) until it expires, because the TURN server still honours it.
#[derive(Debug)]
struct LiveCredential {
    conn: Option<ConnId>,
    expires_at: Millis,
}

#[derive(Debug, Default)]
pub(super) struct TurnLedger {
    live: HashMap<ClientKey, Vec<LiveCredential>>,
}

impl TurnLedger {
    /// Forgets expired credentials and the address groups left empty.
    pub(super) fn expire(&mut self, now: Millis) {
        for live in self.live.values_mut() {
            live.retain(|l| l.expires_at > now);
        }
        self.live.retain(|_, live| !live.is_empty());
    }

    /// The connection is gone, but its credential keeps counting until it expires.
    pub(super) fn orphan(&mut self, holder: Holder) {
        let Some(live) = self.live.get_mut(&holder.net) else {
            return;
        };
        for l in live.iter_mut().filter(|l| l.conn == Some(holder.conn)) {
            l.conn = None;
        }
    }

    /// Records a new credential for `holder`, unless its address group is at the cap. A new
    /// credential supersedes the member's previous one in the count.
    pub(super) fn grant(&mut self, holder: Holder, now: Millis, policy: TurnPolicy) -> bool {
        let live = self.live.entry(holder.net).or_default();
        live.retain(|l| l.expires_at > now);
        let expires_at = now.saturating_add(policy.ttl_ms);
        if let Some(own) = live.iter_mut().find(|l| l.conn == Some(holder.conn)) {
            own.expires_at = expires_at;
            return true;
        }
        if live.len() >= policy.max_live_per_addr {
            return false;
        }
        live.push(LiveCredential {
            conn: Some(holder.conn),
            expires_at,
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POLICY: TurnPolicy = TurnPolicy {
        ttl_ms: 1_000,
        max_live_per_addr: 1,
    };

    fn holder(conn: u64) -> Holder {
        Holder {
            net: ClientKey(1),
            conn: ConnId(conn),
        }
    }

    #[test]
    fn the_cap_counts_credentials_of_gone_connections_until_they_expire() {
        let mut ledger = TurnLedger::default();
        assert!(ledger.grant(holder(1), 0, POLICY));
        assert!(!ledger.grant(holder(2), 10, POLICY));
        ledger.orphan(holder(1));
        assert!(!ledger.grant(holder(2), 999, POLICY));
        assert!(ledger.grant(holder(2), 1_000, POLICY));
    }

    #[test]
    fn a_new_credential_supersedes_the_members_previous_one() {
        let mut ledger = TurnLedger::default();
        assert!(ledger.grant(holder(1), 0, POLICY));
        assert!(ledger.grant(holder(1), 500, POLICY));
        assert!(!ledger.grant(holder(2), 1_400, POLICY));
    }

    #[test]
    fn renewal_is_due_at_half_the_lifetime_and_never_at_zero() {
        assert_eq!(POLICY.renew_after(), 500);
        let tiny = TurnPolicy {
            ttl_ms: 1,
            max_live_per_addr: 1,
        };
        assert_eq!(tiny.renew_after(), 1);
    }
}
