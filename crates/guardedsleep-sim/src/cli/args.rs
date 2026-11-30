//! The arguments after the subcommand: `--flag value` options and plain operands.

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

    pub fn has(&self, flag: &str) -> bool {
        self.0.iter().any(|a| a == flag)
    }

    /// The value after the first occurrence of `name`.
    pub fn opt(&self, name: &str) -> Option<String> {
        self.0
            .iter()
            .position(|a| a == name)
            .and_then(|i| self.0.get(i + 1).cloned())
    }

    /// Every value of `name` (the flag may repeat).
    pub fn all(&self, name: &str) -> Vec<String> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, a)| *a == name)
            .filter_map(|(i, _)| self.0.get(i + 1).cloned())
            .collect()
    }
}
