//! Position in the message text: peeking, skipping whitespace and reading words.

use super::choice::{Word, WordKind};

pub struct Cursor {
    chars: Vec<char>,
    pos: usize,
}

impl Cursor {
    pub fn new(src: &str) -> Cursor {
        Cursor {
            chars: src.chars().collect(),
            pos: 0,
        }
    }

    /// An error message that names the current character offset.
    pub fn fail(&self, msg: &str) -> String {
        format!("{msg} at offset {}", self.pos)
    }

    pub fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    /// The character after the current one.
    pub fn peek_next(&self) -> Option<char> {
        self.chars.get(self.pos + 1).copied()
    }

    pub fn bump(&mut self) {
        self.pos += 1;
    }

    /// Consumes the current character and the one after it (a doubled apostrophe).
    pub fn bump_pair(&mut self) {
        self.pos += 2;
    }

    pub fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    /// Consumes `expected` if it is the current character.
    pub fn eat(&mut self, expected: char) -> bool {
        let found = self.peek() == Some(expected);
        if found {
            self.bump();
        }
        found
    }

    /// The characters up to the first one that fails `keep`.
    fn take_while(&mut self, keep: impl Fn(char) -> bool) -> String {
        let start = self.pos;
        while self.peek().is_some_and(&keep) {
            self.bump();
        }
        self.chars[start..self.pos].iter().collect()
    }

    /// A run of ASCII letters (the argument type).
    pub fn letters(&mut self) -> String {
        self.take_while(|c| c.is_ascii_alphabetic())
    }

    /// A word up to whitespace, `,`, `{` or `}`; it must be what `kind` accepts.
    pub fn word(&mut self, kind: WordKind) -> Result<String, String> {
        self.skip_whitespace();
        let w = self.take_while(|c| !c.is_whitespace() && !matches!(c, ',' | '{' | '}'));
        if w.is_empty() || !kind.accepts(&Word(&w)) {
            return Err(self.fail(&format!("invalid {} \"{w}\"", kind.describe())));
        }
        Ok(w)
    }
}
