//! The two argument types of the subset, `plural` and `select`, and what their cases may be named.

use super::{Case, Node};

/// A word of the message text: the characters up to whitespace, `,`, `{` or `}`.
#[derive(Clone, Copy)]
pub struct Word<'a>(pub &'a str);

impl Word<'_> {
    fn is_name(&self) -> bool {
        let mut it = self.0.chars();
        matches!(it.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
            && it.all(|c| c.is_ascii_alphanumeric() || c == '_')
    }

    fn is_select_key(&self) -> bool {
        !self.0.is_empty()
            && self
                .0
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
    }

    fn is_plural_selector(&self) -> bool {
        let w = self.0;
        matches!(w, "zero" | "one" | "two" | "few" | "many" | "other")
            || (w.len() > 1 && w.starts_with('=') && w[1..].chars().all(|c| c.is_ascii_digit()))
    }

    /// The argument type a word names.
    pub fn choice(&self) -> Option<Choice> {
        match self.0 {
            "plural" => Some(Choice::Plural),
            "select" => Some(Choice::Select),
            _ => None,
        }
    }
}

/// What a word is expected to be: its validity check and its name in an error.
#[derive(Clone, Copy)]
pub enum WordKind {
    ArgumentName,
    PluralSelector,
    SelectSelector,
}

impl WordKind {
    pub fn accepts(self, word: &Word) -> bool {
        match self {
            WordKind::ArgumentName => word.is_name(),
            WordKind::PluralSelector => word.is_plural_selector(),
            WordKind::SelectSelector => word.is_select_key(),
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            WordKind::ArgumentName => "argument name",
            WordKind::PluralSelector => "plural selector",
            WordKind::SelectSelector => "select selector",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Choice {
    Plural,
    Select,
}

impl Choice {
    pub fn keyword(self) -> &'static str {
        match self {
            Choice::Plural => "plural",
            Choice::Select => "select",
        }
    }

    /// What the case selectors of this type may be.
    pub fn selector(self) -> WordKind {
        match self {
            Choice::Plural => WordKind::PluralSelector,
            Choice::Select => WordKind::SelectSelector,
        }
    }

    /// Whether `#` is live inside the cases of this type.
    pub fn counts(self) -> bool {
        matches!(self, Choice::Plural)
    }

    pub fn node(self, name: String, cases: Vec<Case>) -> Node {
        match self {
            Choice::Plural => Node::Plural { name, cases },
            Choice::Select => Node::Select { name, cases },
        }
    }
}
