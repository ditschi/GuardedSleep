//! Key references inside one source text.

use std::collections::HashSet;
use std::str::Chars;

const ANDROID_PREFIXES: [&str; 4] = ["R.string.", "R.plurals.", "@string/", "@plurals/"];

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_token_char(c: char) -> bool {
    is_name_char(c) || c == '.'
}

/// The text of one client source file.
pub struct SourceText<'a>(pub &'a str);

impl SourceText<'_> {
    /// Resource names referenced in the text.
    pub fn android_refs(&self) -> HashSet<String> {
        let mut out = HashSet::new();
        for prefix in ANDROID_PREFIXES {
            for (i, _) in self.0.match_indices(prefix) {
                let name: String = self.0[i + prefix.len()..]
                    .chars()
                    .take_while(|c| is_name_char(*c))
                    .collect();
                if !name.is_empty() {
                    out.insert(name);
                }
            }
        }
        out
    }

    /// Quoted dotted tokens (`"a.b.c"`) of the text.
    pub fn web_literals(&self) -> HashSet<String> {
        let mut out = HashSet::new();
        let mut chars = self.0.chars();
        while let Some(c) = chars.next() {
            let Some(quote) = Quote::opening(c) else {
                continue;
            };
            out.extend(quote.dotted_token(&mut chars));
        }
        out
    }
}

/// The quote character that opened a string literal.
struct Quote(char);

impl Quote {
    fn opening(c: char) -> Option<Quote> {
        matches!(c, '"' | '\'' | '`').then_some(Quote(c))
    }

    /// The dotted token of the literal whose opening quote was just read: `None` when the literal
    /// holds other characters, is not closed or has no dot.
    fn dotted_token(&self, rest: &mut Chars) -> Option<String> {
        let mut token = String::new();
        for c in rest.by_ref() {
            if c == self.0 {
                return token.contains('.').then_some(token);
            }
            if !is_token_char(c) {
                return None;
            }
            token.push(c);
        }
        None
    }
}
