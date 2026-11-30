//! Messages parsed into ICU syntax trees.

use crate::catalogue::{Flat, Locale};
use crate::icu::{Node, collect_args, parse};
use crate::issues::Issues;

/// Messages with their parsed ICU syntax tree, in file order.
pub type Parsed = Vec<(String, Vec<Node>)>;

pub fn parse_all(flat: &Flat, locale: Locale, issues: &mut Issues) -> Parsed {
    flat.iter()
        .filter_map(|(k, m)| match parse(m) {
            Ok(n) => Some((k.clone(), n)),
            Err(e) => {
                issues.push(format!("{locale}: \"{k}\": parse error: {e}"));
                None
            }
        })
        .collect()
}

/// The arguments of a message as a sorted `name:kind` list, comparable across locales.
pub fn signature(nodes: &[Node]) -> String {
    let mut v: Vec<String> = collect_args(nodes)
        .into_iter()
        .map(|(n, k)| format!("{n}:{}", k.as_str()))
        .collect();
    v.sort();
    v.join(", ")
}
