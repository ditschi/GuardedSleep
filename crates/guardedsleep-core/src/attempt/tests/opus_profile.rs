//! The speech-grade Opus profile on offers as real browsers write them (`quiet-link-no-rtp`).

use crate::attempt::apply_opus_profile;

const PROFILE: &str =
    "stereo=0;sprop-stereo=0;maxplaybackrate=16000;useinbandfec=1;usedtx=0;maxaveragebitrate=24000";

const CHROME: &str = "v=0\r\no=- 1 2 IN IP4 127.0.0.1\r\ns=-\r\nt=0 0\r\na=group:BUNDLE 0\r\n\
m=audio 9 UDP/TLS/RTP/SAVPF 111 63 9 0\r\nc=IN IP4 0.0.0.0\r\na=ice-ufrag:abcd\r\n\
a=fingerprint:sha-256 AA:BB:CC\r\na=setup:actpass\r\na=mid:0\r\na=sendrecv\r\n\
a=rtpmap:111 opus/48000/2\r\na=rtcp-fb:111 transport-cc\r\n\
a=fmtp:111 minptime=10;useinbandfec=1\r\na=rtpmap:63 red/48000/2\r\n\
a=fmtp:63 111/111\r\na=rtpmap:9 G722/8000\r\na=rtpmap:0 PCMU/8000\r\na=ptime:20\r\n";

const FIREFOX: &str = "v=0\r\ns=-\r\nt=0 0\r\nm=audio 9 UDP/TLS/RTP/SAVPF 109 9\r\n\
a=fingerprint:sha-256 11:22\r\na=rtpmap:109 opus/48000/2\r\n\
a=fmtp:109 maxplaybackrate=48000;stereo=1;useinbandfec=1;usedtx=1\r\n\
a=rtpmap:9 G722/8000/1\r\na=maxptime:120\r\n";

const LIBWEBRTC_NO_FMTP: &str = "v=0\ns=-\nt=0 0\nm=audio 9 UDP/TLS/RTP/SAVPF 111\n\
a=fingerprint:sha-256 33:44\na=rtpmap:111 opus/48000/2\n";

fn lines(sdp: &str) -> Vec<&str> {
    sdp.split("\r\n").collect()
}

// spec: audio-monitoring/default-profile
#[test]
fn chrome_offer_gets_the_profile_and_keeps_other_parameters() {
    let out = apply_opus_profile(CHROME);
    assert!(
        out.contains("a=fmtp:111 minptime=10;useinbandfec=1;stereo=0;sprop-stereo=0;maxplaybackrate=16000;usedtx=0;maxaveragebitrate=24000\r\n"),
        "{out}"
    );
    assert!(out.contains("a=ptime:60\r\n"));
    assert!(out.contains("a=maxptime:60\r\n"));
    assert!(!out.contains("a=ptime:20"));
    // Other codecs and their lines stay.
    assert!(out.contains("a=fmtp:63 111/111\r\n"));
    assert!(out.contains("a=rtpmap:9 G722/8000\r\n"));
}

// spec: audio-monitoring/default-profile
#[test]
fn the_dtls_fingerprint_and_ice_lines_are_unchanged() {
    for sdp in [CHROME, FIREFOX, LIBWEBRTC_NO_FMTP] {
        let out = apply_opus_profile(sdp);
        for keep in [
            "a=fingerprint:",
            "a=ice-ufrag:",
            "a=setup:",
            "a=mid:",
            "m=audio",
            "v=0",
        ] {
            let before: Vec<_> = sdp.lines().filter(|l| l.starts_with(keep)).collect();
            let after: Vec<_> = out.lines().filter(|l| l.starts_with(keep)).collect();
            assert_eq!(before, after, "{keep}");
        }
    }
}

// spec: audio-monitoring/default-profile
#[test]
fn firefox_offer_with_stereo_and_dtx_is_forced_to_the_profile() {
    let out = apply_opus_profile(FIREFOX);
    assert!(
        out.contains("a=fmtp:109 maxplaybackrate=16000;stereo=0;useinbandfec=1;usedtx=0;sprop-stereo=0;maxaveragebitrate=24000\r\n"),
        "{out}"
    );
    assert_eq!(out.matches("a=maxptime:").count(), 1);
    assert!(out.contains("a=maxptime:60\r\n"));
    assert!(out.contains("a=ptime:60\r\n"));
}

// spec: audio-monitoring/default-profile
#[test]
fn a_bare_lf_offer_without_fmtp_gets_a_line_and_keeps_its_line_endings() {
    let out = apply_opus_profile(LIBWEBRTC_NO_FMTP);
    assert!(!out.contains('\r'));
    assert!(
        out.contains(&format!(
            "a=rtpmap:111 opus/48000/2\na=fmtp:111 {PROFILE}\n"
        )),
        "{out}"
    );
    assert!(out.ends_with("a=maxptime:60\n"));
}

#[test]
fn the_profile_is_idempotent() {
    for sdp in [CHROME, FIREFOX, LIBWEBRTC_NO_FMTP] {
        let once = apply_opus_profile(sdp);
        assert_eq!(apply_opus_profile(&once), once);
    }
}

#[test]
fn rejected_and_non_opus_audio_sections_and_other_media_are_left_alone() {
    let sdp = "v=0\r\nm=audio 0 UDP/TLS/RTP/SAVPF 111\r\na=rtpmap:111 opus/48000/2\r\n\
m=audio 9 UDP/TLS/RTP/SAVPF 0\r\na=rtpmap:0 PCMU/8000\r\n\
m=video 9 UDP/TLS/RTP/SAVPF 96\r\na=rtpmap:96 opus/48000/2\r\na=ptime:20\r\n";
    assert_eq!(apply_opus_profile(sdp), sdp);
}

#[test]
fn every_live_audio_section_is_rewritten() {
    let sdp = "v=0\r\nm=audio 9 X 111\r\na=rtpmap:111 opus/48000/2\r\n\
m=audio 9 X 112\r\na=rtpmap:112 OPUS/48000/2\r\n";
    let out = apply_opus_profile(sdp);
    assert_eq!(out.matches("a=ptime:60").count(), 2);
    assert!(out.contains(&format!("a=fmtp:111 {PROFILE}")));
    assert!(out.contains(&format!("a=fmtp:112 {PROFILE}")));
    assert_eq!(lines(&out).first(), Some(&"v=0"));
}

#[test]
fn text_that_is_not_an_sdp_comes_back_unchanged() {
    for s in ["", "hello", "\r\n\r\n"] {
        assert_eq!(apply_opus_profile(s), s);
    }
}
