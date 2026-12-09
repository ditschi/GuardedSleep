//! The Opus profile of the remote description (`quiet-link-no-rtp`, `audio-monitoring`).

use crate::attempt::apply_opus_profile;

const PROFILE: &str =
    "stereo=0;sprop-stereo=0;maxplaybackrate=16000;useinbandfec=1;usedtx=0;maxaveragebitrate=24000";

/// Shaped like a Chromium offer: Opus with minptime and fec, a stereo-capable rtpmap, and the
/// DTLS and ICE lines the rewrite must leave alone.
const CHROMIUM_OFFER: &str = "v=0\r\n\
o=- 4611731400430051336 2 IN IP4 127.0.0.1\r\n\
s=-\r\n\
t=0 0\r\n\
a=group:BUNDLE 0 1\r\n\
m=audio 9 UDP/TLS/RTP/SAVPF 111 63 9 0 8\r\n\
c=IN IP4 0.0.0.0\r\n\
a=ice-ufrag:abcd\r\n\
a=ice-pwd:0123456789abcdef0123456789\r\n\
a=fingerprint:sha-256 AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99\r\n\
a=setup:actpass\r\n\
a=mid:0\r\n\
a=sendonly\r\n\
a=rtpmap:111 opus/48000/2\r\n\
a=rtcp-fb:111 transport-cc\r\n\
a=fmtp:111 minptime=10;useinbandfec=1\r\n\
a=rtpmap:9 G722/8000\r\n\
m=audio 9 UDP/TLS/RTP/SAVPF 111\r\n\
a=mid:1\r\n\
a=recvonly\r\n\
a=rtpmap:111 opus/48000/2\r\n\
a=fmtp:111 minptime=10;useinbandfec=1\r\n";

/// Shaped like a Firefox offer: Opus on payload 109, `maxplaybackrate` and `stereo` present.
const FIREFOX_OFFER: &str = "v=0\r\n\
o=mozilla...THIS_IS_SDPARTA-99.0 1 0 IN IP4 0.0.0.0\r\n\
s=-\r\n\
t=0 0\r\n\
m=audio 9 UDP/TLS/RTP/SAVPF 109 9 0 8 101\r\n\
c=IN IP4 0.0.0.0\r\n\
a=sendonly\r\n\
a=fingerprint:sha-256 11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00\r\n\
a=rtpmap:109 opus/48000/2\r\n\
a=fmtp:109 maxplaybackrate=48000;stereo=1;useinbandfec=1\r\n\
a=ptime:20\r\n\
a=rtpmap:101 telephone-event/8000\r\n\
a=fmtp:101 0-15\r\n";

/// Shaped like a libwebrtc Android answer: no fmtp at all for Opus, DTX offered by default.
const ANDROID_ANSWER: &str = "v=0\r\n\
o=- 8 2 IN IP4 127.0.0.1\r\n\
s=-\r\n\
t=0 0\r\n\
m=audio 9 UDP/TLS/RTP/SAVPF 111\r\n\
c=IN IP4 0.0.0.0\r\n\
a=recvonly\r\n\
a=ice-ufrag:wxyz\r\n\
a=fingerprint:sha-256 99:88:77:66:55:44:33:22:11:00:FF:EE:DD:CC:BB:AA:99:88:77:66:55:44:33:22:11:00:FF:EE:DD:CC:BB:AA\r\n\
a=rtpmap:111 opus/48000/2\r\n\
m=audio 9 UDP/TLS/RTP/SAVPF 111\r\n\
a=sendonly\r\n\
a=rtpmap:111 opus/48000/2\r\n";

fn fmtp_of(sdp: &str, pt: &str) -> Vec<String> {
    let prefix = format!("a=fmtp:{pt} ");
    sdp.split("\r\n")
        .filter_map(|l| l.strip_prefix(prefix.as_str()))
        .map(str::to_owned)
        .collect()
}

fn params(fmtp: &str) -> Vec<&str> {
    fmtp.split(';').collect()
}

fn assert_profile(fmtp: &str) {
    for want in PROFILE.split(';') {
        assert!(params(fmtp).contains(&want), "{want} missing in {fmtp}");
    }
}

fn count(sdp: &str, line: &str) -> usize {
    sdp.split("\r\n").filter(|l| *l == line).count()
}

/// Every line that is not part of the Opus profile, in order.
fn untouched(sdp: &str) -> Vec<&str> {
    sdp.split("\r\n")
        .filter(|l| {
            !l.starts_with("a=fmtp:111 ")
                && !l.starts_with("a=fmtp:109 ")
                && !l.starts_with("a=ptime:")
                && !l.starts_with("a=maxptime:")
        })
        .collect()
}

// spec: audio-monitoring/default-profile
#[test]
fn a_chromium_offer_gets_the_profile_on_both_audio_lines() {
    let out = apply_opus_profile(CHROMIUM_OFFER);
    let fmtps = fmtp_of(&out, "111");
    assert_eq!(fmtps.len(), 2, "{out}");
    for f in &fmtps {
        assert_profile(f);
        assert!(params(f).contains(&"minptime=10"), "kept minptime: {f}");
    }
    assert_eq!(count(&out, "a=ptime:60"), 2, "{out}");
    assert_eq!(count(&out, "a=maxptime:60"), 2, "{out}");
}

// spec: audio-monitoring/default-profile
#[test]
fn a_firefox_offer_replaces_existing_values_instead_of_adding_a_second() {
    let out = apply_opus_profile(FIREFOX_OFFER);
    let fmtps = fmtp_of(&out, "109");
    assert_eq!(fmtps.len(), 1, "{out}");
    assert_profile(&fmtps[0]);
    let p = params(&fmtps[0]);
    assert!(!p.contains(&"maxplaybackrate=48000"), "{}", fmtps[0]);
    assert!(!p.contains(&"stereo=1"), "{}", fmtps[0]);
    assert_eq!(
        count(&out, "a=ptime:60"),
        1,
        "the old ptime is replaced: {out}"
    );
    assert_eq!(count(&out, "a=ptime:20"), 0, "{out}");
    assert_eq!(count(&out, "a=maxptime:60"), 1, "{out}");
}

// spec: audio-monitoring/default-profile
#[test]
fn an_android_answer_without_fmtp_gets_one_for_each_opus_line() {
    let out = apply_opus_profile(ANDROID_ANSWER);
    let fmtps = fmtp_of(&out, "111");
    assert_eq!(fmtps.len(), 2, "{out}");
    fmtps.iter().for_each(|f| assert_profile(f));
    assert_eq!(count(&out, "a=ptime:60"), 2, "{out}");
}

// spec: audio-monitoring/default-profile
#[test]
fn everything_else_stays_byte_identical_and_crlf_is_kept() {
    for sdp in [CHROMIUM_OFFER, FIREFOX_OFFER, ANDROID_ANSWER] {
        let out = apply_opus_profile(sdp);
        assert_ne!(out, sdp, "the profile was not applied");
        assert_eq!(untouched(&out), untouched(sdp));
        assert!(!out.replace("\r\n", "").contains('\n'), "bare LF");
        assert!(out.ends_with("\r\n"));
        for kept in ["a=fingerprint:", "a=ice-ufrag:", "a=setup:", "a=mid:"] {
            let find = |s: &str| {
                s.split("\r\n")
                    .find(|l| l.starts_with(kept))
                    .map(str::to_owned)
            };
            assert_eq!(find(&out), find(sdp), "{kept}");
        }
    }
}

// spec: audio-monitoring/default-profile
#[test]
fn a_description_without_opus_is_returned_unchanged() {
    let sdp = "v=0\r\nm=audio 9 UDP/TLS/RTP/SAVPF 0\r\na=rtpmap:0 PCMU/8000\r\na=sendonly\r\n";
    assert_eq!(apply_opus_profile(sdp), sdp);
    assert_eq!(apply_opus_profile(""), "");
}

// spec: audio-monitoring/default-profile
#[test]
fn applying_the_profile_twice_gives_the_same_text() {
    let once = apply_opus_profile(CHROMIUM_OFFER);
    assert_ne!(once, CHROMIUM_OFFER);
    assert_eq!(apply_opus_profile(&once), once);
}
