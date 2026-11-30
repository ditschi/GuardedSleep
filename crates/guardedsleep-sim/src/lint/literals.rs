//! Literals a shareable trace must not contain: addresses, dates and real hosts.

/// One string value of a trace.
pub struct TraceString<'a>(pub &'a str);

impl TraceString<'_> {
    /// The simulation's own mailbox addresses (`wss://relay-<n>.invalid`, a reserved name that no
    /// real server has) are labels, not endpoints: they may stay in a shareable trace.
    pub fn without_synthetic_urls(&self) -> String {
        const HEAD: &str = "wss://relay-";
        const TAIL: &str = ".invalid";
        let mut out = String::new();
        let mut rest = self.0;
        while let Some(i) = rest.find(HEAD) {
            let after = &rest[i + HEAD.len()..];
            let digits = after.bytes().take_while(u8::is_ascii_digit).count();
            out.push_str(&rest[..i]);
            let tail = &after[digits..];
            // The label ends the host name: `.invalid.example.org` is a real host.
            let ends = tail.strip_prefix(TAIL).filter(|t| {
                !t.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-')
            });
            if let (true, Some(t)) = (digits > 0, ends) {
                rest = t;
            } else {
                out.push_str(HEAD);
                rest = after;
            }
        }
        out.push_str(rest);
        out
    }

    pub fn has_ipv4(&self) -> bool {
        self.0
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .any(|t| {
                let parts: Vec<&str> = t.split('.').collect();
                parts.len() == 4
                    && parts.iter().all(|p| {
                        !p.is_empty() && p.len() <= 3 && p.parse::<u16>().is_ok_and(|n| n <= 255)
                    })
            })
    }

    pub fn has_ipv6(&self) -> bool {
        self.0
            .split(|c: char| !(c.is_ascii_hexdigit() || c == ':'))
            .any(|t| {
                t.matches(':').count() >= 2
                    && t.split(':')
                        .all(|g| g.len() <= 4 && g.bytes().all(|b| b.is_ascii_hexdigit()))
            })
    }

    pub fn has_iso_date(&self) -> bool {
        self.0.as_bytes().windows(10).any(|w| {
            w[..4].iter().all(u8::is_ascii_digit)
                && w[4] == b'-'
                && w[5..7].iter().all(u8::is_ascii_digit)
                && w[7] == b'-'
                && w[8..10].iter().all(u8::is_ascii_digit)
        })
    }
}
