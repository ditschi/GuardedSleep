//! Queries over a parsed message.

use super::{ArgKind, Node};

/// Argument names with their kind, in order of first appearance.
pub fn collect_args(nodes: &[Node]) -> Vec<(String, ArgKind)> {
    let mut out = Vec::new();
    collect_into(nodes, &mut out);
    out
}

/// A name seen as a plain argument first and as a plural or select later takes the later kind.
fn note_arg(into: &mut Vec<(String, ArgKind)>, name: &str, kind: ArgKind) {
    match into.iter_mut().find(|(n, _)| n == name) {
        None => into.push((name.to_string(), kind)),
        Some((_, k)) if *k == ArgKind::Simple => *k = kind,
        Some(_) => {}
    }
}

fn collect_into(nodes: &[Node], into: &mut Vec<(String, ArgKind)>) {
    for n in nodes {
        match n {
            Node::Arg(name) => note_arg(into, name, ArgKind::Simple),
            Node::Plural { name, cases } => {
                note_arg(into, name, ArgKind::Plural);
                cases.iter().for_each(|c| collect_into(&c.body, into));
            }
            Node::Select { name, cases } => {
                note_arg(into, name, ArgKind::Select);
                cases.iter().for_each(|c| collect_into(&c.body, into));
            }
            Node::Text(_) | Node::Pound => {}
        }
    }
}

/// All plural nodes in the message, nested ones included.
pub fn plural_nodes(nodes: &[Node]) -> Vec<&Node> {
    let mut out = Vec::new();
    plurals_into(nodes, &mut out);
    out
}

fn plurals_into<'a>(nodes: &'a [Node], out: &mut Vec<&'a Node>) {
    for n in nodes {
        match n {
            Node::Plural { cases, .. } => {
                out.push(n);
                cases.iter().for_each(|c| plurals_into(&c.body, out));
            }
            Node::Select { cases, .. } => cases.iter().for_each(|c| plurals_into(&c.body, out)),
            Node::Text(_) | Node::Arg(_) | Node::Pound => {}
        }
    }
}

pub fn has_select(nodes: &[Node]) -> bool {
    nodes.iter().any(|n| match n {
        Node::Select { .. } => true,
        Node::Plural { cases, .. } => cases.iter().any(|c| has_select(&c.body)),
        Node::Text(_) | Node::Arg(_) | Node::Pound => false,
    })
}
