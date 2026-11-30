//! Character and shape rules for the values of the lists: they end up in URLs, a CSP header and
//! generated source.

/// EU member states, the EEA states outside the EU, and Switzerland (ISO 3166-1 alpha-2).
const ALLOWED_COUNTRIES: &[&str] = &[
    // EU
    "AT", "BE", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IE", "IT", "LV",
    "LT", "LU", "MT", "NL", "PL", "PT", "RO", "SK", "SI", "ES", "SE", // EEA
    "IS", "LI", "NO", // Switzerland
    "CH",
];

const MAX_HOST_LEN: usize = 253;
const MAX_LABEL_LEN: usize = 63;

/// One DNS label of a host name.
struct Label<'a>(&'a str);

impl Label<'_> {
    fn is_lowercase(&self) -> bool {
        let text = self.0;
        let inner_hyphens_only = !text.starts_with('-') && !text.ends_with('-');
        (1..=MAX_LABEL_LEN).contains(&text.len())
            && inner_hyphens_only
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }

    fn is_numeric(&self) -> bool {
        self.0.bytes().all(|b| b.is_ascii_digit())
    }
}

/// The kinds of values the lists hold, each with its character and shape rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// A DNS host name: lower-case labels of letters, digits and `-`, at least one dot. IP
    /// literals, schemes, ports and paths are not host names here (the value ends up in a URL, a
    /// CSP header and generated source). A dotted name made only of digits is an IPv4 literal.
    Host,
    /// An EU, EEA or CH ISO 3166-1 alpha-2 code.
    Country,
    /// Display text that ends up in generated source and the UI: printable ASCII without quote,
    /// backslash, dollar or angle brackets.
    PlainText,
    /// An `https://` link without characters that could break out of generated source.
    HttpsLink,
    /// A WebSocket path: `/` first, then letters, digits and `/-_.`.
    WsPath,
}

impl Rule {
    pub fn accepts(self, text: &str) -> bool {
        let text = Text(text);
        match self {
            Rule::Host => text.is_host(),
            Rule::Country => text.is_country(),
            Rule::PlainText => text.is_plain(),
            Rule::HttpsLink => text.is_https_link(),
            Rule::WsPath => text.is_ws_path(),
        }
    }
}

/// A value under the rules above.
struct Text<'a>(&'a str);

impl Text<'_> {
    fn labels(&self) -> impl Iterator<Item = Label<'_>> {
        self.0.split('.').map(Label)
    }

    fn is_host(&self) -> bool {
        self.0.len() <= MAX_HOST_LEN
            && self.0.contains('.')
            && self.labels().all(|l| l.is_lowercase())
            && !self.labels().all(|l| l.is_numeric())
    }

    fn is_country(&self) -> bool {
        ALLOWED_COUNTRIES.contains(&self.0)
    }

    fn is_plain(&self) -> bool {
        let text = self.0;
        !text.trim().is_empty()
            && text.trim() == text
            && text
                .bytes()
                .all(|b| (0x20..0x7f).contains(&b) && !b"\"\\$<>`".contains(&b))
    }

    fn is_https_link(&self) -> bool {
        self.0.strip_prefix("https://").is_some_and(|rest| {
            rest.contains('.')
                && rest
                    .bytes()
                    .all(|b| b.is_ascii_graphic() && !b"\"\\$<>`'".contains(&b))
        })
    }

    fn is_ws_path(&self) -> bool {
        self.0.starts_with('/')
            && self.0.len() > 1
            && self
                .0
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/-_.".contains(&b))
    }
}
