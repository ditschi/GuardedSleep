//! A parsed message back to ICU text; `parse(serialize(n)) == n`.

use super::Node;

pub fn serialize(nodes: &[Node], in_plural: bool) -> String {
    let mut out = String::new();
    for n in nodes {
        match n {
            Node::Text(t) => push_text(&mut out, t, in_plural),
            Node::Arg(name) => out.push_str(&format!("{{{name}}}")),
            Node::Pound => out.push('#'),
            Node::Plural { name, cases } => {
                push_choice(&mut out, ("plural", name), cases, true);
            }
            Node::Select { name, cases } => {
                push_choice(&mut out, ("select", name), cases, in_plural);
            }
        }
    }
    out
}

/// Literal text with apostrophe quoting for `'`, braces and (in a plural) `#`.
fn push_text(out: &mut String, text: &str, in_plural: bool) {
    for c in text.chars() {
        match c {
            '\'' => out.push_str("''"),
            '{' | '}' => {
                out.push('\'');
                out.push(c);
                out.push('\'');
            }
            '#' if in_plural => out.push_str("'#'"),
            _ => out.push(c),
        }
    }
}

/// `{name, kind, sel {body} ...}`; `nested_plural` says whether `#` is live inside the bodies.
fn push_choice(
    out: &mut String,
    (kind, name): (&str, &str),
    cases: &[super::Case],
    nested_plural: bool,
) {
    let body: Vec<String> = cases
        .iter()
        .map(|c| format!("{} {{{}}}", c.sel, serialize(&c.body, nested_plural)))
        .collect();
    out.push_str(&format!("{{{name}, {kind}, {}}}", body.join(" ")));
}
