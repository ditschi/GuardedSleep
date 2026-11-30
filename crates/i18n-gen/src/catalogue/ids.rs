//! The two identifiers of the catalogue, borrowed from it.

use std::fmt;

use super::MASTER;

/// A locale tag (`de`, `zh-Hans`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Locale<'a>(pub &'a str);

impl Locale<'static> {
    /// The reference locale every other locale is checked against.
    pub const MASTER: Locale<'static> = Locale(MASTER);
}

impl Locale<'_> {
    pub fn is_master(&self) -> bool {
        self.0 == MASTER
    }
}

impl fmt::Display for Locale<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// A message key as a dot path (`native.alertNoiseTitle`); its first segment is the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageKey<'a>(pub &'a str);

impl MessageKey<'_> {
    /// The top-level group (`core`, `native`, `shared`, `web`, ...).
    pub fn group(&self) -> &str {
        self.0.split('.').next().unwrap_or("")
    }
}

impl fmt::Display for MessageKey<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_names_its_group() {
        assert_eq!(MessageKey("native.ui.title").group(), "native");
        assert_eq!(MessageKey("").group(), "");
        assert_eq!(MessageKey("native.ui.title").to_string(), "native.ui.title");
    }

    #[test]
    fn only_the_master_tag_is_the_master() {
        assert!(Locale("en").is_master());
        assert!(Locale::MASTER.is_master());
        assert!(!Locale("de").is_master());
        assert_eq!(Locale("zh-Hans").to_string(), "zh-Hans");
    }
}
