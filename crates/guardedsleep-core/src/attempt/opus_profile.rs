//! The Opus profile of every remote description (`quiet-link-no-rtp`): mono, wideband, 24 kbit/s,
//! in-band FEC, no DTX, 60 ms frames. A pure text rewrite of the audio m-lines that touches
//! nothing else, so the DTLS fingerprint and the ICE lines stay byte-identical.

/// Returns `sdp` with the Opus profile applied to every audio m-line that offers Opus.
///
/// RED stub: returns the SDP unchanged.
pub fn apply_opus_profile(sdp: &str) -> String {
    sdp.to_owned()
}
