//! Finding the host names of `stun:` / `turn:` URLs and bare `stun*` names in a text.

use super::SourceFile;
use super::host::Host;
use super::syntax::{Tail, host_byte};

/// A host named on a 1-based line.
pub struct Sighting {
    pub line: usize,
    pub host: Host,
}

/// Sightings without repeats: one host named twice on a line counts once.
#[derive(Default)]
struct Sightings(Vec<Sighting>);

impl Sightings {
    fn add(&mut self, sighting: Sighting) {
        let seen = self
            .0
            .iter()
            .any(|s| s.line == sighting.line && s.host == sighting.host);
        if !seen {
            self.0.push(sighting);
        }
    }
}

/// One line of a text.
struct Line<'a> {
    /// 1-based.
    number: usize,
    text: &'a str,
}

/// A four-letter keyword (`stun`, `turn`) that starts a word on a line.
struct Mention<'a> {
    line: &'a str,
    start: usize,
}

const KEYWORD_LEN: usize = 4;

/// The two schemes the lint looks for.
#[derive(Clone, Copy)]
pub enum Keyword {
    Stun,
    Turn,
}

impl Keyword {
    fn word(self) -> &'static str {
        match self {
            Keyword::Stun => "stun",
            Keyword::Turn => "turn",
        }
    }

    /// The host a mention of this keyword names, if it names one.
    fn host_of(self, mention: &Mention) -> Option<String> {
        match self {
            Keyword::Stun => mention.stun_host(),
            Keyword::Turn => mention.turn_host(),
        }
    }
}

impl<'a> Line<'a> {
    /// Every place the keyword starts a word (not preceded by a host character or `_`), ignoring
    /// case. A keyword cannot overlap itself, so each place is a separate mention.
    fn mentions(&self, keyword: Keyword) -> impl Iterator<Item = Mention<'a>> + use<'a> {
        let line = self.text;
        let bytes = line.as_bytes();
        let starts_word = move |i: usize| {
            i == 0
                || !bytes
                    .get(i - 1)
                    .is_some_and(|b| host_byte(*b) || *b == b'_')
        };
        let is_keyword = move |i: usize| {
            bytes
                .get(i..i + KEYWORD_LEN)
                .is_some_and(|w| w.eq_ignore_ascii_case(keyword.word().as_bytes()))
        };
        (0..bytes.len())
            .filter(move |i| starts_word(*i) && is_keyword(*i))
            .map(move |start| Mention { line, start })
    }
}

impl<'a> Mention<'a> {
    /// The text after the keyword.
    fn rest(&self) -> Tail<'a> {
        Tail(self.line.get(self.start + KEYWORD_LEN..).unwrap_or(""))
    }

    /// The host this `stun` mention names: a `stun:` / `stuns:` URL host, or a bare name such as
    /// `stun1.example.org`.
    fn stun_host(&self) -> Option<String> {
        match self.rest().url_host() {
            Some(host) => (!host.is_empty() && host.contains(|c: char| c.is_ascii_alphanumeric()))
                .then_some(host),
            None => self.bare_host(),
        }
    }

    /// `stun.example` / `stun1.example`: the keyword, optional digits, then a dot. Two dots in all:
    /// `stun.rs` (a file name in a comment) is not a host.
    fn bare_host(&self) -> Option<String> {
        let rest = self.rest().0;
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if rest.as_bytes().get(digits) != Some(&b'.') {
            return None;
        }
        let host: String = self
            .line
            .get(self.start..)
            .unwrap_or("")
            .bytes()
            .take_while(|b| host_byte(*b))
            .map(char::from)
            .collect();
        let host = host.trim_end_matches(['.', '-']).to_owned();
        (host.matches('.').count() >= 2).then_some(host)
    }

    /// The host of a `turn:` / `turns:` URL. A name that does not start like a host (`turn:.host`,
    /// a malformed-input fixture) is not one.
    fn turn_host(&self) -> Option<String> {
        let host = self.rest().url_host()?;
        host.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '[')
            .then_some(host)
    }
}

impl SourceFile<'_> {
    /// Every host named with `keyword` in the text, with its 1-based line. One host named twice
    /// on a line counts once.
    pub fn hosts_named(&self, keyword: Keyword) -> Vec<Sighting> {
        let mut found = Sightings::default();
        for (idx, text) in self.text.lines().enumerate() {
            let line = Line {
                number: idx + 1,
                text,
            };
            for mention in line.mentions(keyword) {
                if let Some(host) = keyword.host_of(&mention) {
                    found.add(Sighting {
                        line: line.number,
                        host: Host(host),
                    });
                }
            }
        }
        found.0
    }
}
