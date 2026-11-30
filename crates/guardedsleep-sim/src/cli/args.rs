//! The arguments after the subcommand: `--flag value` options and plain operands.

/// A command-line option, spelled once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flag(pub &'static str);

impl Flag {
    pub const SEED: Flag = Flag("--seed");
    pub const SEEDS: Flag = Flag("--seeds");
    pub const TRACE_OUT: Flag = Flag("--trace-out");
    pub const OUT: Flag = Flag("--out");
    pub const EVENTS: Flag = Flag("--events");
    pub const SELF_CHECK: Flag = Flag("--self-check");
    pub const PSK_B64URL: Flag = Flag("--psk-b64url");
    pub const PARENT_SECRET_HEX: Flag = Flag("--parent-secret-hex");
    pub const TURN_PASSWORD: Flag = Flag("--turn-password");
    pub const EXTRA_CANARY_FILE: Flag = Flag("--extra-canary-file");

    /// Whether an argument is this option.
    pub fn is(self, arg: &str) -> bool {
        self.0 == arg
    }
}

pub struct Args<'a>(&'a [String]);

impl<'a> Args<'a> {
    pub fn new(args: &'a [String]) -> Self {
        Args(args)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn first(&self) -> Option<&'a String> {
        self.0.first()
    }

    pub fn iter(&self) -> std::slice::Iter<'a, String> {
        self.0.iter()
    }

    pub fn has(&self, flag: Flag) -> bool {
        self.0.iter().any(|a| flag.is(a))
    }

    /// The value after the first occurrence of `flag`.
    pub fn opt(&self, flag: Flag) -> Option<String> {
        self.0
            .iter()
            .position(|a| flag.is(a))
            .and_then(|i| self.0.get(i + 1).cloned())
    }

    /// Every value of `flag` (it may repeat).
    pub fn all(&self, flag: Flag) -> Vec<String> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, a)| flag.is(a))
            .filter_map(|(i, _)| self.0.get(i + 1).cloned())
            .collect()
    }
}
