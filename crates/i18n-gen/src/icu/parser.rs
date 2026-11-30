//! Recursive-descent parser of the ICU subset. Errors name the character offset.

use super::choice::{Choice, is_name};
use super::cursor::Cursor;
use super::{Case, Node};

pub fn parse(src: &str) -> Result<Vec<Node>, String> {
    let mut p = Parser {
        cur: Cursor::new(src),
    };
    p.message(false, true)
}

struct Parser {
    cur: Cursor,
}

/// Nodes of a message under construction: finished nodes plus the literal text since the last one.
#[derive(Default)]
struct Segments {
    nodes: Vec<Node>,
    text: String,
}

impl Segments {
    fn flush(&mut self) {
        if !self.text.is_empty() {
            self.nodes.push(Node::Text(std::mem::take(&mut self.text)));
        }
    }

    fn node(&mut self, node: Node) {
        self.flush();
        self.nodes.push(node);
    }

    fn finish(mut self) -> Vec<Node> {
        self.flush();
        self.nodes
    }
}

impl Parser {
    /// The message up to a closing brace (left unread) or the end; a closing brace at the top
    /// level is unmatched.
    fn message(&mut self, in_plural: bool, top: bool) -> Result<Vec<Node>, String> {
        let mut out = Segments::default();
        while let Some(c) = self.cur.peek() {
            if c == '}' {
                if top {
                    return Err(self.cur.fail("unmatched \"}\""));
                }
                break;
            }
            self.step(in_plural, &mut out)?;
        }
        Ok(out.finish())
    }

    /// Consumes the current character (and whatever it opens).
    fn step(&mut self, in_plural: bool, out: &mut Segments) -> Result<(), String> {
        match self.cur.peek() {
            Some('{') => out.node(self.argument(in_plural)?),
            Some('#') if in_plural => {
                out.node(Node::Pound);
                self.cur.bump();
            }
            Some('\'') => self.apostrophe(out, in_plural)?,
            Some(c) => {
                out.text.push(c);
                self.cur.bump();
            }
            None => {}
        }
        Ok(())
    }

    /// `''` is one apostrophe; one before a brace (or `#` in a plural) starts a quote; any other
    /// is literal.
    fn apostrophe(&mut self, out: &mut Segments, in_plural: bool) -> Result<(), String> {
        match self.cur.peek_next() {
            Some('\'') => {
                out.text.push('\'');
                self.cur.advance(2);
                Ok(())
            }
            Some('{' | '}') => self.quoted(out),
            Some('#') if in_plural => self.quoted(out),
            _ => {
                out.text.push('\'');
                self.cur.bump();
                Ok(())
            }
        }
    }

    fn quoted(&mut self, out: &mut Segments) -> Result<(), String> {
        self.cur.bump();
        loop {
            match self.cur.peek() {
                None => return Err(self.cur.fail("unterminated apostrophe quote")),
                Some('\'') if self.cur.peek_next() == Some('\'') => {
                    out.text.push('\'');
                    self.cur.advance(2);
                }
                Some('\'') => {
                    self.cur.bump();
                    return Ok(());
                }
                Some(c) => {
                    out.text.push(c);
                    self.cur.bump();
                }
            }
        }
    }

    /// `{name}`, or `{name, plural|select, cases}`; the opening brace is at the position.
    fn argument(&mut self, in_plural: bool) -> Result<Node, String> {
        self.cur.bump();
        let name = self.cur.word(is_name, "argument name")?;
        if self.name_is_complete()? {
            return Ok(Node::Arg(name));
        }
        let choice = self.choice()?;
        let cases = self.cases(choice, in_plural)?;
        if !cases.iter().any(|c| c.sel == "other") {
            let kind = choice.keyword();
            return Err(self
                .cur
                .fail(&format!("{kind} \"{name}\" is missing the \"other\" case")));
        }
        Ok(choice.node(name, cases))
    }

    /// After the argument name: `}` ends a plain argument, `,` continues with a type.
    fn name_is_complete(&mut self) -> Result<bool, String> {
        self.cur.skip_whitespace();
        let complete = match self.cur.peek() {
            Some('}') => true,
            Some(',') => false,
            _ => return Err(self.cur.fail("expected \",\" or \"}\"")),
        };
        self.cur.bump();
        Ok(complete)
    }

    /// The argument type and the comma after it.
    fn choice(&mut self) -> Result<Choice, String> {
        self.cur.skip_whitespace();
        let kind = self.cur.letters();
        let Some(choice) = Choice::from_keyword(&kind) else {
            return Err(self.cur.fail(&format!(
                "unsupported argument type \"{kind}\" (only plural and select)"
            )));
        };
        self.cur.skip_whitespace();
        if !self.cur.eat(',') {
            return Err(self.cur.fail("expected \",\" after argument type"));
        }
        Ok(choice)
    }

    /// The `selector {body}` pairs up to and including the closing brace.
    fn cases(&mut self, choice: Choice, in_plural: bool) -> Result<Vec<Case>, String> {
        let mut cases: Vec<Case> = Vec::new();
        loop {
            self.cur.skip_whitespace();
            match self.cur.peek() {
                Some('}') => {
                    self.cur.bump();
                    return Ok(cases);
                }
                None => return Err(self.cur.fail("unterminated argument")),
                _ => {}
            }
            let (valid, what) = choice.selector();
            let sel = self.cur.word(valid, what)?;
            if cases.iter().any(|c| c.sel == sel) {
                return Err(self.cur.fail(&format!("duplicate selector \"{sel}\"")));
            }
            let body = self.case_body(&sel, choice.counts() || in_plural)?;
            cases.push(Case { sel, body });
        }
    }

    /// `{message}` after a selector.
    fn case_body(&mut self, sel: &str, in_plural: bool) -> Result<Vec<Node>, String> {
        self.cur.skip_whitespace();
        if !self.cur.eat('{') {
            return Err(self
                .cur
                .fail(&format!("expected \"{{\" after selector \"{sel}\"")));
        }
        let body = self.message(in_plural, false)?;
        if !self.cur.eat('}') {
            return Err(self.cur.fail(&format!("unterminated case \"{sel}\"")));
        }
        Ok(body)
    }
}
