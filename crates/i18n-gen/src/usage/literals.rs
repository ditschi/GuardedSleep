//! Key references inside one source text.

use std::collections::HashSet;
use std::str::Chars;

const ANDROID_PREFIXES: [&str; 4] = ["R.string.", "R.plurals.", "@string/", "@plurals/"];

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Resource names referenced in one source text.
pub fn android_refs_in(src: &str, out: &mut HashSet<String>) {
    for prefix in ANDROID_PREFIXES {
        for (i, _) in src.match_indices(prefix) {
            let name: String = src[i + prefix.len()..]
                .chars()
                .take_while(|c| is_name_char(*c))
                .collect();
            if !name.is_empty() {
                out.insert(name);
            }
        }
    }
}

fn is_quote(c: char) -> bool {
    matches!(c, '"' | '\'' | '`')
}

fn is_token_char(c: char) -> bool {
    is_name_char(c) || c == '.'
}

/// The dotted token of a string literal whose opening quote was just read: `None` when the literal
/// holds other characters, is not closed or has no dot.
fn dotted_token(rest: &mut Chars, quote: char) -> Option<String> {
    let mut token = String::new();
    for c in rest.by_ref() {
        if c == quote {
            return token.contains('.').then_some(token);
        }
        if !is_token_char(c) {
            return None;
        }
        token.push(c);
    }
    None
}

/// Quoted dotted tokens (`"a.b.c"`) of one source text.
pub fn web_literals_in(src: &str, out: &mut HashSet<String>) {
    let mut chars = src.chars();
    while let Some(c) = chars.next() {
        if !is_quote(c) {
            continue;
        }
        out.extend(dotted_token(&mut chars, c));
    }
}
