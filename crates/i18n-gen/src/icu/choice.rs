//! The two argument types of the subset, `plural` and `select`, and what their cases may be named.

use super::{Case, Node};

pub fn is_name(w: &str) -> bool {
    let mut it = w.chars();
    matches!(it.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && it.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn is_select_key(w: &str) -> bool {
    !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn is_plural_selector(w: &str) -> bool {
    matches!(w, "zero" | "one" | "two" | "few" | "many" | "other")
        || (w.len() > 1 && w.starts_with('=') && w[1..].chars().all(|c| c.is_ascii_digit()))
}

#[derive(Clone, Copy)]
pub enum Choice {
    Plural,
    Select,
}

impl Choice {
    pub fn from_keyword(word: &str) -> Option<Choice> {
        match word {
            "plural" => Some(Choice::Plural),
            "select" => Some(Choice::Select),
            _ => None,
        }
    }

    pub fn keyword(self) -> &'static str {
        match self {
            Choice::Plural => "plural",
            Choice::Select => "select",
        }
    }

    /// The validity check of a case selector and what to call it in an error.
    pub fn selector(self) -> (fn(&str) -> bool, &'static str) {
        match self {
            Choice::Plural => (is_plural_selector, "plural selector"),
            Choice::Select => (is_select_key, "select selector"),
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
