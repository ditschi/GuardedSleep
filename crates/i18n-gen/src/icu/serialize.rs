//! A parsed message back to ICU text; `parse(serialize(n)) == n`.

use std::fmt;

use super::choice::Choice;
use super::{Case, Node};

pub fn serialize(nodes: &[Node], in_plural: bool) -> String {
    let mut out = String::new();
    for n in nodes {
        match n {
            Node::Text(text) => out.push_str(&Quoted { text, in_plural }.to_string()),
            Node::Arg(name) => out.push_str(&format!("{{{name}}}")),
            Node::Pound => out.push('#'),
            Node::Plural { name, cases } => {
                out.push_str(&choice_text(Choice::Plural, name, cases, in_plural))
            }
            Node::Select { name, cases } => {
                out.push_str(&choice_text(Choice::Select, name, cases, in_plural));
            }
        }
    }
    out
}

/// Literal text with apostrophe quoting for `'`, braces and (in a plural) `#`.
struct Quoted<'a> {
    text: &'a str,
    in_plural: bool,
}

impl fmt::Display for Quoted<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in self.text.chars() {
            match c {
                '\'' => f.write_str("''")?,
                '{' | '}' => write!(f, "'{c}'")?,
                '#' if self.in_plural => f.write_str("'#'")?,
                _ => write!(f, "{c}")?,
            }
        }
        Ok(())
    }
}

/// `{name, kind, sel {body} ...}`; `#` is live inside the bodies of a plural and of whatever
/// sits in a plural.
fn choice_text(choice: Choice, name: &str, cases: &[Case], in_plural: bool) -> String {
    let nested_plural = choice.counts() || in_plural;
    let body: Vec<String> = cases
        .iter()
        .map(|c| format!("{} {{{}}}", c.sel, serialize(&c.body, nested_plural)))
        .collect();
    format!("{{{name}, {}, {}}}", choice.keyword(), body.join(" "))
}
