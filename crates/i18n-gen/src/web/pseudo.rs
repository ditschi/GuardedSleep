//! Pseudo-locales: accented and lengthened text, and right-to-left bidi override, to find layout
//! and hard-coded text problems without a translation.

use crate::icu::{Case, Node, parse, serialize};

fn accent(c: char) -> char {
    const LOWER: &str = "áƀçðéƒĝĥíĵķļɱñöþǫŕšţüṽŵẋýž";
    const UPPER: &str = "ÁƁÇÐÉƑĜĤÍĴĶĻṀÑÖÞǪŔŠŢÜṼŴẊÝŽ";
    if c.is_ascii_lowercase() {
        LOWER.chars().nth((c as u8 - b'a') as usize).unwrap_or(c)
    } else if c.is_ascii_uppercase() {
        UPPER.chars().nth((c as u8 - b'A') as usize).unwrap_or(c)
    } else {
        c
    }
}

fn pseudo_nodes(nodes: &[Node]) -> Vec<Node> {
    let mut visible = 0;
    let mut out: Vec<Node> = nodes
        .iter()
        .map(|n| match n {
            Node::Text(t) => {
                visible += t.chars().count();
                Node::Text(t.chars().map(accent).collect())
            }
            Node::Plural { name, cases } => Node::Plural {
                name: name.clone(),
                cases: pseudo_cases(cases),
            },
            Node::Select { name, cases } => Node::Select {
                name: name.clone(),
                cases: pseudo_cases(cases),
            },
            other => other.clone(),
        })
        .collect();
    if visible > 0 {
        out.push(Node::Text("~".repeat((visible * 2).div_ceil(5))));
    }
    out
}

fn pseudo_cases(cases: &[Case]) -> Vec<Case> {
    cases
        .iter()
        .map(|c| Case {
            sel: c.sel.clone(),
            body: pseudo_nodes(&c.body),
        })
        .collect()
}

/// Accented, ~40 % longer, wrapped in brackets; arguments and ICU syntax are preserved.
pub fn pseudo_message(msg: &str) -> Result<String, String> {
    let mut nodes = vec![Node::Text("⟦".into())];
    nodes.extend(pseudo_nodes(&parse(msg)?));
    nodes.push(Node::Text("⟧".into()));
    Ok(serialize(&nodes, false))
}

pub(super) const RLM: char = '\u{200F}';
pub(super) const RLO: char = '\u{202E}';
pub(super) const PDF: char = '\u{202C}';

fn rtl_nodes(nodes: &[Node]) -> Vec<Node> {
    nodes
        .iter()
        .map(|n| match n {
            Node::Text(t) => Node::Text(format!("{RLO}{t}{PDF}")),
            Node::Plural { name, cases } => Node::Plural {
                name: name.clone(),
                cases: rtl_cases(cases),
            },
            Node::Select { name, cases } => Node::Select {
                name: name.clone(),
                cases: rtl_cases(cases),
            },
            other => other.clone(),
        })
        .collect()
}

fn rtl_cases(cases: &[Case]) -> Vec<Case> {
    cases
        .iter()
        .map(|c| Case {
            sel: c.sel.clone(),
            body: rtl_nodes(&c.body),
        })
        .collect()
}

/// RTL pseudo-locale: every text run is bidi-overridden (RLO..PDF, so its letters render
/// mirrored) and the message is marked right-to-left (RLM); arguments and ICU syntax are
/// preserved. It exercises layout mirroring and bidi handling without an Arabic translation.
pub fn pseudo_rtl_message(msg: &str) -> Result<String, String> {
    let mut nodes = vec![Node::Text(RLM.to_string())];
    nodes.extend(rtl_nodes(&parse(msg)?));
    nodes.push(Node::Text(RLM.to_string()));
    Ok(serialize(&nodes, false))
}
