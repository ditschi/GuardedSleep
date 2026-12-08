//! The Opus profile of every remote description (`quiet-link-no-rtp`): mono, wideband, 24 kbit/s,
//! in-band FEC, no DTX, 60 ms frames. A pure text rewrite of the audio m-lines that touches
//! nothing else, so the DTLS fingerprint and the ICE lines stay byte-identical.

/// The fmtp parameters every Opus payload type carries after the rewrite.
const PROFILE: [(&str, &str); 6] = [
    ("stereo", "0"),
    ("sprop-stereo", "0"),
    ("maxplaybackrate", "16000"),
    ("useinbandfec", "1"),
    ("usedtx", "0"),
    ("maxaveragebitrate", "24000"),
];

/// Returns `sdp` with the Opus profile applied to every audio m-line that offers Opus: the
/// profile parameters replace the same ones in the fmtp line (others are kept), a missing fmtp
/// line is added, and `ptime`/`maxptime` become 60. Applying it twice changes nothing more.
pub fn apply_opus_profile(sdp: &str) -> String {
    let mut sections: Vec<Vec<&str>> = vec![Vec::new()];
    for line in sdp.split("\r\n") {
        if line.starts_with("m=") {
            sections.push(Vec::new());
        }
        if let Some(last) = sections.last_mut() {
            last.push(line);
        }
    }
    sections
        .iter()
        .flat_map(|section| rewrite_section(section))
        .collect::<Vec<_>>()
        .join("\r\n")
}

/// The payload type of an `a=rtpmap` line that names Opus.
fn opus_payload(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("a=rtpmap:")?;
    let (pt, codec) = rest.split_once(' ')?;
    codec
        .to_ascii_lowercase()
        .starts_with("opus/")
        .then_some(pt)
}

fn fmtp_payload(line: &str) -> Option<&str> {
    line.strip_prefix("a=fmtp:")?
        .split_once(' ')
        .map(|(pt, _)| pt)
}

fn rewrite_section(lines: &[&str]) -> Vec<String> {
    let opus: Vec<&str> = lines.iter().filter_map(|l| opus_payload(l)).collect();
    if opus.is_empty() {
        return lines.iter().map(|l| (*l).to_owned()).collect();
    }
    let has_fmtp = |pt: &str| lines.iter().any(|l| fmtp_payload(l) == Some(pt));
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + 4);
    let mut last_fmtp = None;
    for line in lines {
        if line.starts_with("a=ptime:") || line.starts_with("a=maxptime:") {
            continue;
        }
        if let Some(pt) = fmtp_payload(line).filter(|pt| opus.contains(pt)) {
            let existing = line.split_once(' ').map_or("", |(_, p)| p);
            out.push(fmtp_line(pt, existing));
            last_fmtp = Some(out.len() - 1);
            continue;
        }
        out.push((*line).to_owned());
        if let Some(pt) = opus_payload(line).filter(|pt| !has_fmtp(pt)) {
            out.push(fmtp_line(pt, ""));
            last_fmtp = Some(out.len() - 1);
        }
    }
    if let Some(at) = last_fmtp {
        out.splice(
            at + 1..at + 1,
            ["a=ptime:60".to_owned(), "a=maxptime:60".to_owned()],
        );
    }
    out
}

/// `existing` without the profile keys, then the profile.
fn fmtp_line(pt: &str, existing: &str) -> String {
    let kept = existing
        .split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .filter(|p| {
            let key = p.split('=').next().unwrap_or_default();
            !PROFILE.iter().any(|(k, _)| *k == key)
        });
    let profile = PROFILE.iter().map(|(k, v)| format!("{k}={v}"));
    let params: Vec<String> = kept.map(str::to_owned).chain(profile).collect();
    format!("a=fmtp:{pt} {}", params.join(";"))
}
