//! The problems a run collects before it decides to fail: one line each, reported together.

use std::ops::Deref;

#[derive(Debug, Default, PartialEq)]
pub struct Issues(Vec<String>);

impl Issues {
    pub fn push(&mut self, problem: String) {
        self.0.push(problem);
    }

    pub fn extend(&mut self, problems: impl IntoIterator<Item = String>) {
        self.0.extend(problems);
    }

    /// The problem list on stderr, headed by its size.
    pub fn print(&self) {
        eprintln!("i18n: {} problem(s)", self.len());
        for problem in &self.0 {
            eprintln!("  - {problem}");
        }
    }
}

impl Issues {
    /// A handle that prefixes every problem with the locale tag.
    pub fn of_locale<'a>(&'a mut self, locale: &'a str) -> LocaleIssues<'a> {
        LocaleIssues {
            locale,
            issues: self,
        }
    }
}

/// The problems of one locale's files: `de: <problem>`.
pub struct LocaleIssues<'a> {
    locale: &'a str,
    issues: &'a mut Issues,
}

impl LocaleIssues<'_> {
    pub fn push(&mut self, problem: String) {
        self.issues.push(format!("{}: {problem}", self.locale));
    }
}

impl Deref for Issues {
    type Target = [String];

    fn deref(&self) -> &[String] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_in_order_and_reads_like_a_slice() {
        let mut issues = Issues::default();
        assert!(issues.is_empty());
        issues.push("first".to_string());
        issues.extend(["second".to_string(), "third".to_string()]);
        assert_eq!(issues.len(), 3);
        assert_eq!(issues[0], "first");
        assert!(issues.iter().any(|i| i == "third"));
    }

    #[test]
    fn locale_problems_carry_the_tag() {
        let mut issues = Issues::default();
        issues
            .of_locale("de")
            .push("empty message \"a.b\"".to_string());
        assert_eq!(issues[0], "de: empty message \"a.b\"");
    }
}
