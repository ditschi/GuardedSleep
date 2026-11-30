//! Android string syntax: escaping, positional arguments and whitespace protection.

use crate::icu::{ArgKind, Node};

const ESCAPES: [(char, &str); 8] = [
    ('\\', "\\\\"),
    ('\'', "\\'"),
    ('"', "\\\""),
    ('&', "&amp;"),
    ('<', "&lt;"),
    ('>', "&gt;"),
    ('\n', "\\n"),
    ('\t', "\\t"),
];

pub fn escape_text(s: &str, formatted: bool) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match ESCAPES.iter().find(|(from, _)| *from == c) {
            Some((_, to)) => out.push_str(to),
            None if c == '%' && formatted => out.push_str("%%"),
            None => out.push(c),
        }
    }
    out
}

/// The arguments of the master message, in master order: positions of `%n$s` / `%n$d`.
pub struct Ctx<'a> {
    pub args: &'a [(String, ArgKind)],
    /// Whether the string is a format string (`%` is escaped as `%%`).
    pub formatted: bool,
}

fn spec(ctx: &Ctx, name: &str) -> Result<String, String> {
    let i = ctx
        .args
        .iter()
        .position(|(n, _)| n == name)
        .ok_or_else(|| format!("unknown argument \"{name}\""))?;
    let t = if ctx.args[i].1 == ArgKind::Plural {
        'd'
    } else {
        's'
    };
    Ok(format!("%{}${t}", i + 1))
}

/// Returns (escaped text, plain text used for whitespace decisions).
pub fn render(nodes: &[Node], ctx: &Ctx, count: Option<&str>) -> Result<(String, String), String> {
    let (mut text, mut plain) = (String::new(), String::new());
    for n in nodes {
        match n {
            Node::Text(t) => {
                text.push_str(&escape_text(t, ctx.formatted));
                plain.push_str(t);
            }
            Node::Arg(name) => {
                let s = spec(ctx, name)?;
                text.push_str(&s);
                plain.push_str(&s);
            }
            Node::Pound => {
                let s = spec(ctx, count.ok_or("# outside plural")?)?;
                text.push_str(&s);
                plain.push_str(&s);
            }
            _ => return Err("nested plural/select".into()),
        }
    }
    Ok((text, plain))
}

/// Protects a leading `@` or `?` and quotes text with edge or doubled whitespace.
pub fn finish((text, plain): (String, String)) -> String {
    let mut t = text;
    if t.starts_with('@') || t.starts_with('?') {
        t.insert(0, '\\');
    }
    let chars: Vec<char> = plain.chars().collect();
    let needs_quote = chars.first().is_some_and(|c| c.is_whitespace())
        || chars.last().is_some_and(|c| c.is_whitespace())
        || chars
            .windows(2)
            .any(|w| w[0].is_whitespace() && w[1].is_whitespace());
    if needs_quote {
        t = format!("\"{t}\"");
    }
    t
}
