//! One message of one locale as Android XML: a `<string>` or a `<plurals>`.

use super::text::{Ctx, finish, render};
use crate::catalogue::{Locale, MessageKey};
use crate::icu::{ArgKind, Case, Node, collect_args, has_select, plural_nodes};
use crate::issues::Issues;

const QUANTITIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

pub struct Entry<'a> {
    locale: Locale<'a>,
    key: MessageKey<'a>,
    nodes: &'a [Node],
    /// Arguments of the master message: their order fixes the positions in every locale.
    args: Vec<(String, ArgKind)>,
}

impl<'a> Entry<'a> {
    pub fn new(
        locale: Locale<'a>,
        key: MessageKey<'a>,
        nodes: &'a [Node],
        master_nodes: &[Node],
    ) -> Self {
        Entry {
            locale,
            key,
            nodes,
            args: collect_args(master_nodes),
        }
    }

    fn fail(&self, issues: &mut Issues, problem: &str) {
        issues.push(format!("{}: \"{}\": {problem}", self.locale, self.key));
    }

    /// The XML of the message, or `None` after the problem went into `issues`.
    pub fn render(&self, issues: &mut Issues) -> Option<String> {
        if has_select(self.nodes) {
            self.fail(
                issues,
                "select is not supported on Android (move it to a web-only group)",
            );
            return None;
        }
        let plurals = plural_nodes(self.nodes);
        if plurals.is_empty() {
            return self.string(issues);
        }
        self.plurals(issues)
    }

    fn string(&self, issues: &mut Issues) -> Option<String> {
        let formatted = !self.args.is_empty();
        let ctx = Ctx {
            args: &self.args,
            formatted,
        };
        let rendered = match render(self.nodes, &ctx, None) {
            Ok(r) => r,
            Err(e) => {
                self.fail(issues, &e);
                return None;
            }
        };
        let body = finish(rendered);
        let attr = if formatted || !body.contains('%') {
            ""
        } else {
            " formatted=\"false\""
        };
        let name = self.key.android_name();
        Some(format!("    <string name=\"{name}\"{attr}>{body}</string>"))
    }

    fn plurals(&self, issues: &mut Issues) -> Option<String> {
        let nodes = self.nodes;
        let top = nodes.iter().enumerate().find_map(|(i, n)| match n {
            Node::Plural { name, cases } => Some((i, name, cases)),
            _ => None,
        });
        let (Some((top, pname, cases)), 1) = (top, plural_nodes(nodes).len()) else {
            self.fail(
                issues,
                "Android supports exactly one top-level plural per message",
            );
            return None;
        };
        if let Some(bad) = cases.iter().find(|c| !QUANTITIES.contains(&c.sel.as_str())) {
            self.fail(
                issues,
                &format!("Android plurals do not support selector \"{}\"", bad.sel),
            );
            return None;
        }
        let ctx = Ctx {
            args: &self.args,
            formatted: true,
        };
        let mut items = Vec::new();
        for Case { sel, body } in cases {
            let mut merged: Vec<Node> = nodes[..top].to_vec();
            merged.extend(body.iter().cloned());
            merged.extend(nodes[top + 1..].iter().cloned());
            match render(&merged, &ctx, Some(pname)) {
                Ok(r) => items.push(format!(
                    "        <item quantity=\"{sel}\">{}</item>",
                    finish(r)
                )),
                Err(e) => self.fail(issues, &e),
            }
        }
        Some(format!(
            "    <plurals name=\"{}\">\n{}\n    </plurals>",
            self.key.android_name(),
            items.join("\n")
        ))
    }
}
