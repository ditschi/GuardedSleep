//! The speech-grade audio profile of `quiet-link-no-rtp`: Opus mono up to 8 kHz, in-band FEC on,
//! DTX off, 24 kbit/s and 60 ms packets, written into the audio sections of an SDP.
//!
//! Pure text in, text out. It changes only the Opus `a=fmtp` line and the `a=ptime` and
//! `a=maxptime` lines of live audio sections; ICE, DTLS fingerprint, directions and every other
//! line stay byte for byte. Where the platform applies it (local or remote description) is the
//! platform's choice (design section 3, Chrome's restriction of local SDP munging).

/// The Opus parameters, in the order they are appended when missing.
const PROFILE: [(&str, &str); 6] = [
    ("stereo", "0"),
    ("sprop-stereo", "0"),
    ("maxplaybackrate", "16000"),
    ("useinbandfec", "1"),
    ("usedtx", "0"),
    ("maxaveragebitrate", "24000"),
];

/// The two packet-time lines: the prefix that finds an existing one and the line that replaces it
/// (60 ms, also as the upper bound).
const TIME_LINES: [(&str, &str); 2] =
    [("a=ptime:", "a=ptime:60"), ("a=maxptime:", "a=maxptime:60")];

/// One SDP line without its terminator, and the terminator it had (`\r\n`, `\n` or none).
struct Line {
    body: String,
    eol: String,
}

/// The payload types `a=rtpmap` names as Opus.
struct OpusTypes(Vec<String>);

/// What was handled while a section's lines were rewritten, so that the rest can be added.
#[derive(Default)]
struct Handled {
    /// Payload types whose `a=fmtp` line was rewritten.
    fmtp: Vec<String>,
    /// The `TIME_LINES` prefixes that were met.
    times: Vec<&'static str>,
}

/// What a line of an Opus audio section becomes.
enum Edit {
    Keep,
    Replace(String),
    Drop,
}

fn split_lines(sdp: &str) -> Vec<Line> {
    sdp.split_inclusive('\n')
        .map(|raw| {
            let body = raw.trim_end_matches(['\r', '\n']);
            Line {
                body: body.to_owned(),
                eol: raw.get(body.len()..).unwrap_or("").to_owned(),
            }
        })
        .collect()
}

impl Line {
    /// A live (not rejected) audio `m=` line.
    fn starts_live_audio(&self) -> bool {
        self.body
            .strip_prefix("m=audio ")
            .is_some_and(|rest| rest.split(' ').next() != Some("0"))
    }

    /// Payload type and encoding of an `a=rtpmap` line.
    fn rtpmap(&self) -> Option<(&str, &str)> {
        self.body.strip_prefix("a=rtpmap:")?.split_once(' ')
    }

    /// Payload type and parameters of an `a=fmtp` line.
    fn fmtp(&self) -> Option<(&str, &str)> {
        self.body.strip_prefix("a=fmtp:")?.split_once(' ')
    }
}

impl OpusTypes {
    fn of(section: &[Line]) -> Self {
        Self(
            section
                .iter()
                .filter_map(Line::rtpmap)
                .filter(|(_, encoding)| encoding.to_ascii_lowercase().starts_with("opus/"))
                .map(|(pt, _)| pt.to_owned())
                .collect(),
        )
    }

    fn has(&self, pt: &str) -> bool {
        self.0.iter().any(|o| o == pt)
    }

    /// Whether the line is an `rtpmap` or `fmtp` of an Opus type.
    fn is_opus_line(&self, line: &Line) -> bool {
        line.rtpmap().is_some_and(|(pt, _)| self.has(pt))
            || line.fmtp().is_some_and(|(pt, _)| self.has(pt))
    }
}

/// The existing parameters with the profile's values set in place, the missing ones appended.
fn merged_parameters(existing: &str) -> String {
    let mut params: Vec<String> = existing
        .split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect();
    for (key, value) in PROFILE {
        let slot = params.iter_mut().find(|p| {
            p.split('=')
                .next()
                .is_some_and(|k| k.trim().eq_ignore_ascii_case(key))
        });
        match slot {
            Some(p) => *p = format!("{key}={value}"),
            None => params.push(format!("{key}={value}")),
        }
    }
    params.join(";")
}

/// Rewrites or drops one line of an Opus audio section and notes it in `seen`.
fn edit_line(line: &Line, opus: &OpusTypes, seen: &mut Handled) -> Edit {
    if let Some((pt, params)) = line.fmtp().filter(|(pt, _)| opus.has(pt)) {
        seen.fmtp.push(pt.to_owned());
        return Edit::Replace(format!("a=fmtp:{pt} {}", merged_parameters(params)));
    }
    let Some((prefix, replacement)) = TIME_LINES
        .iter()
        .find(|(prefix, _)| line.body.starts_with(prefix))
    else {
        return Edit::Keep;
    };
    // A second line of the same kind would contradict the first.
    if seen.times.contains(prefix) {
        return Edit::Drop;
    }
    seen.times.push(prefix);
    Edit::Replace((*replacement).to_owned())
}

/// The lines an Opus section still lacks after its own lines were rewritten.
/// Their terminators are empty: [`insert_after_opus`] gives them the section's own.
fn missing_lines(opus: &OpusTypes, seen: &Handled) -> Vec<Line> {
    let fmtp = opus
        .0
        .iter()
        .filter(|pt| !seen.fmtp.contains(pt))
        .map(|pt| format!("a=fmtp:{pt} {}", merged_parameters("")));
    let times = TIME_LINES
        .iter()
        .filter(|(prefix, _)| !seen.times.contains(prefix))
        .map(|(_, line)| (*line).to_owned());
    fmtp.chain(times)
        .map(|body| Line {
            body,
            eol: String::new(),
        })
        .collect()
}

/// Rewrites one live audio section; a section without Opus is returned as it was.
fn rewrite_section(section: Vec<Line>) -> Vec<Line> {
    let opus = OpusTypes::of(&section);
    if opus.0.is_empty() {
        return section;
    }
    let mut seen = Handled::default();
    let mut out: Vec<Line> = Vec::with_capacity(section.len() + 4);
    for l in section {
        match edit_line(&l, &opus, &mut seen) {
            Edit::Keep => out.push(l),
            Edit::Replace(body) => out.push(Line { body, eol: l.eol }),
            Edit::Drop => {}
        }
    }
    insert_after_opus(&mut out, &opus, missing_lines(&opus, &seen));
    out
}

/// Puts `missing` after the last Opus `rtpmap` or `fmtp` line, in the section's own line ending.
fn insert_after_opus(out: &mut Vec<Line>, opus: &OpusTypes, missing: Vec<Line>) {
    if missing.is_empty() {
        return;
    }
    let anchor = out
        .iter()
        .rposition(|l| opus.is_opus_line(l))
        .map_or(out.len(), |i| i + 1);
    let before = anchor.checked_sub(1).and_then(|i| out.get(i));
    let eol = before
        .map(|l| l.eol.clone())
        .filter(|e| !e.is_empty())
        .unwrap_or_else(|| "\r\n".to_owned());
    // The last line of an SDP may have had no terminator: it gets one, the new last line none.
    let was_last_unterminated = anchor == out.len() && before.is_some_and(|l| l.eol.is_empty());
    let count = missing.len();
    let inserted = missing.into_iter().enumerate().map(|(i, line)| Line {
        body: line.body,
        eol: if was_last_unterminated && i + 1 == count {
            String::new()
        } else {
            eol.clone()
        },
    });
    let tail: Vec<Line> = out.drain(anchor..).collect();
    if let Some(last) = out.last_mut().filter(|_| was_last_unterminated) {
        last.eol.clone_from(&eol);
    }
    out.extend(inserted);
    out.extend(tail);
}

/// Applies the profile to every live audio section of `sdp` (offer or answer).
pub fn apply_opus_profile(sdp: &str) -> String {
    // Each section starts at an `m=` line; the first one holds the session-level lines.
    let mut sections: Vec<(bool, Vec<Line>)> = vec![(false, Vec::new())];
    for line in split_lines(sdp) {
        if line.body.starts_with("m=") {
            sections.push((line.starts_live_audio(), Vec::new()));
        }
        if let Some((_, lines)) = sections.last_mut() {
            lines.push(line);
        }
    }
    sections
        .into_iter()
        .flat_map(
            |(audio, lines)| {
                if audio { rewrite_section(lines) } else { lines }
            },
        )
        .map(|l| l.body + &l.eol)
        .collect()
}
