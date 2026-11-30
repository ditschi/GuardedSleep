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

pub fn is_allowed_country(code: &str) -> bool {
    ALLOWED_COUNTRIES.contains(&code)
}

fn is_lowercase_label(label: &str) -> bool {
    let inner_hyphens_only = !label.starts_with('-') && !label.ends_with('-');
    (1..=MAX_LABEL_LEN).contains(&label.len())
        && inner_hyphens_only
        && label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A dotted name made only of digits is an IPv4 literal, not a host name.
fn is_numeric_only(host: &str) -> bool {
    host.split('.')
        .all(|label| label.bytes().all(|b| b.is_ascii_digit()))
}

/// A DNS host name: lower-case labels of letters, digits and `-`, at least one dot. IP literals,
/// schemes, ports and paths are not host names here (the value ends up in a URL, a CSP header and
/// generated source).
pub fn valid_host(host: &str) -> bool {
    host.len() <= MAX_HOST_LEN
        && host.contains('.')
        && host.split('.').all(is_lowercase_label)
        && !is_numeric_only(host)
}

/// Display text that ends up in generated source and the UI: printable ASCII without quote,
/// backslash, dollar or angle brackets.
pub fn plain_text(text: &str) -> bool {
    !text.trim().is_empty()
        && text.trim() == text
        && text
            .bytes()
            .all(|b| (0x20..0x7f).contains(&b) && !b"\"\\$<>`".contains(&b))
}

pub fn valid_policy(link: &str) -> bool {
    link.strip_prefix("https://").is_some_and(|rest| {
        rest.contains('.')
            && rest
                .bytes()
                .all(|b| b.is_ascii_graphic() && !b"\"\\$<>`'".contains(&b))
    })
}

/// A WebSocket path: `/` first, then letters, digits and `/-_.`.
pub fn valid_path(path: &str) -> bool {
    path.starts_with('/')
        && path.len() > 1
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/-_.".contains(&b))
}
