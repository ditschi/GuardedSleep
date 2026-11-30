//! Fixed ICU subset: literal text, `{arg}`, plural, select, `#`, apostrophe quoting. Nothing else.

mod choice;
mod cursor;
mod parser;
mod serialize;
mod walk;

pub use parser::parse;
pub use serialize::serialize;
pub use walk::{collect_args, has_select, plural_nodes};

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Text(String),
    Arg(String),
    Pound,
    Plural { name: String, cases: Vec<Case> },
    Select { name: String, cases: Vec<Case> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Case {
    pub sel: String,
    pub body: Vec<Node>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgKind {
    Simple,
    Plural,
    Select,
}

impl ArgKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ArgKind::Simple => "simple",
            ArgKind::Plural => "plural",
            ArgKind::Select => "select",
        }
    }
}

#[cfg(test)]
mod tests;
