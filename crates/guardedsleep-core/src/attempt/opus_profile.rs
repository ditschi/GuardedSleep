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

/// Packet time and its upper bound, in milliseconds.
const PTIME_MS: &str = "60";

/// One SDP line without its terminator, and the terminator it had (`\r\n`, `\n` or none).
struct Line {
    body: String,
    eol: String,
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

/// A live (not rejected) audio `m=` line.
fn starts_live_audio(body: &str) -> bool {
    body.strip_prefix("m=audio ")
        .is_some_and(|rest| rest.split(' ').next() != Some("0"))
}

/// The payload types `a=rtpmap` names as Opus.
fn opus_payload_types(section: &[Line]) -> Vec<String> {
    section
        .iter()
        .filter_map(|l| {
            let (pt, encoding) = l.body.strip_prefix("a=rtpmap:")?.split_once(' ')?;
            encoding
                .to_ascii_lowercase()
                .starts_with("opus/")
                .then(|| pt.to_owned())
        })
        .collect()
}

fn fmtp_payload_type(body: &str) -> Option<&str> {
    body.strip_prefix("a=fmtp:")?.split(' ').next()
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

fn profile_parameters() -> String {
    merged_parameters("")
}

/// Rewrites one live audio section; a section without Opus is returned as it was.
fn rewrite_section(section: &[Line]) -> Vec<Line> {
    let pts = opus_payload_types(section);
    if pts.is_empty() {
        return section
            .iter()
            .map(|l| Line {
                body: l.body.clone(),
                eol: l.eol.clone(),
            })
            .collect();
    }
    let mut out: Vec<Line> = Vec::with_capacity(section.len() + pts.len() + 2);
    let mut fmtp_done: Vec<&str> = Vec::new();
    let (mut ptime_done, mut maxptime_done) = (false, false);
    for l in section {
        let body = l.body.as_str();
        let replaced =
            if let Some(pt) = fmtp_payload_type(body).filter(|p| pts.iter().any(|o| o == p)) {
                fmtp_done.push(pt);
                let params = body.split_once(' ').map_or("", |(_, rest)| rest);
                Some(format!("a=fmtp:{pt} {}", merged_parameters(params)))
            } else if body.starts_with("a=ptime:") {
                if std::mem::replace(&mut ptime_done, true) {
                    continue;
                }
                Some(format!("a=ptime:{PTIME_MS}"))
            } else if body.starts_with("a=maxptime:") {
                if std::mem::replace(&mut maxptime_done, true) {
                    continue;
                }
                Some(format!("a=maxptime:{PTIME_MS}"))
            } else {
                None
            };
        out.push(Line {
            body: replaced.unwrap_or_else(|| l.body.clone()),
            eol: l.eol.clone(),
        });
    }
    let mut missing: Vec<String> = pts
        .iter()
        .filter(|pt| !fmtp_done.contains(&pt.as_str()))
        .map(|pt| format!("a=fmtp:{pt} {}", profile_parameters()))
        .collect();
    if !ptime_done {
        missing.push(format!("a=ptime:{PTIME_MS}"));
    }
    if !maxptime_done {
        missing.push(format!("a=maxptime:{PTIME_MS}"));
    }
    insert_after_opus(&mut out, &pts, missing);
    out
}

/// Puts `missing` after the last Opus `rtpmap` or `fmtp` line, in the section's own line ending.
fn insert_after_opus(out: &mut Vec<Line>, pts: &[String], missing: Vec<String>) {
    if missing.is_empty() {
        return;
    }
    let anchor = out
        .iter()
        .rposition(|l| {
            let b = l.body.as_str();
            b.strip_prefix("a=rtpmap:")
                .and_then(|r| r.split(' ').next())
                .is_some_and(|pt| pts.iter().any(|o| o == pt))
                || fmtp_payload_type(b).is_some_and(|pt| pts.iter().any(|o| o == pt))
        })
        .map_or(out.len(), |i| i + 1);
    let before = anchor.checked_sub(1).and_then(|i| out.get(i));
    let eol = before
        .map(|l| l.eol.clone())
        .filter(|e| !e.is_empty())
        .unwrap_or_else(|| "\r\n".to_owned());
    // The last line of an SDP may have had no terminator: it gets one, the new last line none.
    let was_last_unterminated = anchor == out.len() && before.is_some_and(|l| l.eol.is_empty());
    let count = missing.len();
    let inserted = missing.into_iter().enumerate().map(|(i, body)| Line {
        body,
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
    let mut out = String::with_capacity(sdp.len() + 256);
    let mut section: Vec<Line> = Vec::new();
    let mut audio = false;
    let mut flush = |section: &mut Vec<Line>, audio: bool| {
        let lines = if audio {
            rewrite_section(section)
        } else {
            std::mem::take(section)
        };
        for l in lines {
            out.push_str(&l.body);
            out.push_str(&l.eol);
        }
        section.clear();
    };
    for line in split_lines(sdp) {
        if line.body.starts_with("m=") {
            flush(&mut section, audio);
            audio = starts_live_audio(&line.body);
        }
        section.push(line);
    }
    flush(&mut section, audio);
    out
}
