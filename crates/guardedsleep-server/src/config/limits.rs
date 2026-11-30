//! Limits with the retired Node server's names and defaults
//! (`git show ae71762d:apps/signaling-server/src/config.ts`).

use super::env::{Env, Flag, Setting, Var};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    pub hello_timeout_ms: u64,
    pub max_parents: usize,
    pub ping_interval_ms: u64,
    pub hello_rate_per_min: u32,
    pub new_room_rate_per_min: u32,
    pub max_connections_per_ip: usize,
    pub frame_rate_unjoined_per_min: u32,
    pub frame_rate_per_min: u32,
    pub trust_proxy: bool,
    pub trusted_proxy_hops: usize,
    pub allowed_origins: Vec<String>,
    pub production: bool,
}

const HELLO_TIMEOUT_MS: Setting<u64> = Setting {
    var: Var("SIGNALING_HELLO_TIMEOUT_MS"),
    range: 1_000..=120_000,
    default: 30_000,
};
const MAX_PARENTS: Setting<usize> = Setting {
    var: Var("SIGNALING_MAX_PARENTS"),
    range: 1..=256,
    default: 1,
};
const PING_INTERVAL_MS: Setting<u64> = Setting {
    var: Var("SIGNALING_PING_INTERVAL_MS"),
    range: 2_000..=u64::MAX,
    default: 10_000,
};
const HELLO_RATE_PER_MIN: Setting<u32> = Setting {
    var: Var("SIGNALING_HELLO_RATE_PER_MIN"),
    range: 0..=100_000,
    default: 20,
};
const NEW_ROOM_RATE_PER_MIN: Setting<u32> = Setting {
    var: Var("SIGNALING_NEW_ROOM_RATE_PER_MIN"),
    range: 0..=100_000,
    default: 10,
};
const MAX_CONNECTIONS_PER_IP: Setting<usize> = Setting {
    var: Var("SIGNALING_MAX_CONNECTIONS_PER_IP"),
    range: 0..=100_000,
    default: 16,
};
const FRAME_RATE_UNJOINED_PER_MIN: Setting<u32> = Setting {
    var: Var("SIGNALING_FRAME_RATE_UNJOINED_PER_MIN"),
    range: 0..=1_000_000,
    default: 120,
};
const FRAME_RATE_PER_MIN: Setting<u32> = Setting {
    var: Var("SIGNALING_FRAME_RATE_PER_MIN"),
    range: 0..=1_000_000,
    default: 600,
};
const TRUSTED_PROXY_HOPS: Setting<usize> = Setting {
    var: Var("SIGNALING_TRUSTED_PROXY_HOPS"),
    range: 1..=usize::MAX,
    default: 1,
};
const TRUST_PROXY: Flag = Flag {
    var: Var("SIGNALING_TRUST_PROXY"),
    value: "1",
};
const PRODUCTION: Flag = Flag {
    var: Var("NODE_ENV"),
    value: "production",
};
const ALLOWED_ORIGINS: Var = Var("SIGNALING_ALLOWED_ORIGINS");

impl Limits {
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        let env = Env(get);
        Self {
            hello_timeout_ms: env.read(&HELLO_TIMEOUT_MS),
            max_parents: env.read(&MAX_PARENTS),
            ping_interval_ms: env.read(&PING_INTERVAL_MS),
            hello_rate_per_min: env.read(&HELLO_RATE_PER_MIN),
            new_room_rate_per_min: env.read(&NEW_ROOM_RATE_PER_MIN),
            max_connections_per_ip: env.read(&MAX_CONNECTIONS_PER_IP),
            frame_rate_unjoined_per_min: env.read(&FRAME_RATE_UNJOINED_PER_MIN),
            frame_rate_per_min: env.read(&FRAME_RATE_PER_MIN),
            trust_proxy: env.is_on(&TRUST_PROXY),
            trusted_proxy_hops: env.read(&TRUSTED_PROXY_HOPS),
            allowed_origins: env.list(ALLOWED_ORIGINS),
            production: env.is_on(&PRODUCTION),
        }
    }

    pub fn from_env() -> Self {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    /// Limits read from `name=value` pairs instead of the environment.
    #[cfg(test)]
    pub(crate) fn from_pairs(pairs: &[(&str, &str)]) -> Self {
        let vars: std::collections::HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        Self::from_lookup(|k| vars.get(k).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The defaults of the Node server.
    fn node_defaults() -> Limits {
        Limits {
            hello_timeout_ms: 30_000,
            max_parents: 1,
            ping_interval_ms: 10_000,
            hello_rate_per_min: 20,
            new_room_rate_per_min: 10,
            max_connections_per_ip: 16,
            frame_rate_unjoined_per_min: 120,
            frame_rate_per_min: 600,
            trust_proxy: false,
            trusted_proxy_hops: 1,
            allowed_origins: Vec::new(),
            production: false,
        }
    }

    /// `name=raw` changes exactly what `change` says, relative to the defaults.
    fn assert_sets(name: &str, raw: &str, change: impl FnOnce(&mut Limits)) {
        let mut expected = node_defaults();
        change(&mut expected);
        assert_eq!(Limits::from_pairs(&[(name, raw)]), expected, "{name}={raw}");
    }

    fn assert_falls_back(name: &str, raw: &str) {
        assert_sets(name, raw, |_| {});
    }

    #[test]
    fn defaults_match_the_node_server() {
        assert_eq!(Limits::from_pairs(&[]), node_defaults());
    }

    #[test]
    fn out_of_range_or_malformed_values_fall_back() {
        assert_falls_back("SIGNALING_HELLO_TIMEOUT_MS", "999");
        assert_falls_back("SIGNALING_MAX_PARENTS", "0");
        assert_falls_back("SIGNALING_PING_INTERVAL_MS", "1999");
        assert_falls_back("SIGNALING_HELLO_RATE_PER_MIN", "-1");
        assert_falls_back("SIGNALING_NEW_ROOM_RATE_PER_MIN", "x");
        assert_falls_back("SIGNALING_MAX_CONNECTIONS_PER_IP", "-3");
        assert_falls_back("SIGNALING_TRUSTED_PROXY_HOPS", "0");
        assert_falls_back("SIGNALING_HELLO_TIMEOUT_MS", "5000ms");
    }

    #[test]
    fn valid_values_are_taken() {
        assert_sets("SIGNALING_HELLO_TIMEOUT_MS", "5000", |l| {
            l.hello_timeout_ms = 5000
        });
        assert_sets("SIGNALING_MAX_PARENTS", "4", |l| l.max_parents = 4);
        assert_sets("SIGNALING_PING_INTERVAL_MS", "2000", |l| {
            l.ping_interval_ms = 2000
        });
        assert_sets("SIGNALING_HELLO_RATE_PER_MIN", "0", |l| {
            l.hello_rate_per_min = 0
        });
        assert_sets("SIGNALING_NEW_ROOM_RATE_PER_MIN", "7", |l| {
            l.new_room_rate_per_min = 7
        });
        assert_sets("SIGNALING_MAX_CONNECTIONS_PER_IP", "4", |l| {
            l.max_connections_per_ip = 4
        });
        assert_sets("SIGNALING_FRAME_RATE_UNJOINED_PER_MIN", "30", |l| {
            l.frame_rate_unjoined_per_min = 30;
        });
        assert_sets("SIGNALING_FRAME_RATE_PER_MIN", "90", |l| {
            l.frame_rate_per_min = 90
        });
        assert_sets("SIGNALING_TRUSTED_PROXY_HOPS", "2", |l| {
            l.trusted_proxy_hops = 2
        });
    }

    #[test]
    fn the_proxy_and_production_switches_need_their_exact_value() {
        assert_sets("SIGNALING_TRUST_PROXY", "1", |l| l.trust_proxy = true);
        assert_falls_back("SIGNALING_TRUST_PROXY", "true");
        assert_sets("NODE_ENV", "production", |l| l.production = true);
        assert_falls_back("NODE_ENV", "development");
    }

    #[test]
    fn allowed_origins_are_trimmed_and_blank_entries_dropped() {
        let raw = " https://a.example , ,https://b.example";
        assert_sets("SIGNALING_ALLOWED_ORIGINS", raw, |l| {
            l.allowed_origins = vec!["https://a.example".into(), "https://b.example".into()];
        });
    }
}
