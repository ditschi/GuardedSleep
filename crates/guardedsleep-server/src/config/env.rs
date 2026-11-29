//! Reading numbers, flags and lists from environment-style lookups, with the fallbacks of the
//! retired Node server: a missing, malformed or out-of-range value is the default.

use std::ops::RangeInclusive;
use std::str::FromStr;

/// The name of an environment variable.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Var(pub(crate) &'static str);

/// A number setting: its variable, the accepted range and the default.
pub(crate) struct Setting<T> {
    pub(crate) var: Var,
    pub(crate) range: RangeInclusive<T>,
    pub(crate) default: T,
}

/// A switch that is on when its variable is exactly `value`.
pub(crate) struct Flag {
    pub(crate) var: Var,
    pub(crate) value: &'static str,
}

/// Comma separated list: entries trimmed, empty ones dropped; unset is empty.
pub(crate) fn csv_list(raw: Option<String>) -> Vec<String> {
    raw.map(|r| {
        r.split(',')
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect()
    })
    .unwrap_or_default()
}

/// A variable lookup: the process environment, or a map in tests.
pub(crate) struct Env<F>(pub(crate) F);

impl<F: Fn(&str) -> Option<String>> Env<F> {
    fn raw(&self, var: Var) -> Option<String> {
        (self.0)(var.0)
    }

    /// The setting's number; anything missing, malformed or out of range is its default.
    pub(crate) fn read<T: FromStr + PartialOrd + Copy>(&self, setting: &Setting<T>) -> T {
        let parsed = self
            .raw(setting.var)
            .and_then(|s| s.trim().parse::<T>().ok());
        match parsed {
            Some(n) if setting.range.contains(&n) => n,
            _ => setting.default,
        }
    }

    pub(crate) fn is_on(&self, flag: &Flag) -> bool {
        self.raw(flag.var).as_deref() == Some(flag.value)
    }

    pub(crate) fn list(&self, var: Var) -> Vec<String> {
        csv_list(self.raw(var))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL: Setting<u32> = Setting {
        var: Var("LEVEL"),
        range: 2..=9_999,
        default: 7,
    };

    fn level_of(value: Option<&str>) -> u32 {
        let value = value.map(str::to_owned);
        Env(|_: &str| value.clone()).read(&LEVEL)
    }

    #[test]
    fn a_number_in_range_is_taken_with_surrounding_blanks_trimmed() {
        assert_eq!(level_of(Some(" 5 ")), 5);
        assert_eq!(level_of(Some("2")), 2);
        assert_eq!(level_of(Some("9999")), 9_999);
    }

    #[test]
    fn anything_else_is_the_default() {
        assert_eq!(level_of(Some("1")), 7);
        assert_eq!(level_of(Some("10000")), 7);
        assert_eq!(level_of(Some("5000ms")), 7);
        assert_eq!(level_of(None), 7);
    }

    #[test]
    fn a_flag_is_on_only_for_its_exact_value() {
        let flag = Flag {
            var: Var("MODE"),
            value: "1",
        };
        assert!(Env(|_: &str| Some("1".to_owned())).is_on(&flag));
        assert!(!Env(|_: &str| Some("true".to_owned())).is_on(&flag));
        assert!(!Env(|_: &str| None).is_on(&flag));
    }

    #[test]
    fn a_list_drops_blank_entries_and_unset_is_empty() {
        assert_eq!(csv_list(Some(" a , ,b".to_owned())), ["a", "b"]);
        assert!(csv_list(None).is_empty());
    }
}
