//! The canaries that are fixed before a run: the PSK with everything derived from it, the seeds
//! and the plaintext-SDP markers.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use guardedsleep_core::envelope::{Purpose, derive_key};
use guardedsleep_core::invite::{InviteMailbox, build_invite};
use guardedsleep_core::mailbox::MailboxKind;
use guardedsleep_core::pairing::{derive_admission_key, derive_room_id};

use super::encodings::{Boundary, Needle};
use super::{Canary, CanarySet};

/// The SDP lines that give plaintext SDP away: label, text and where a match counts.
const SDP_MARKERS: [(&str, &str, Boundary); 5] = [
    (
        "sdp marker a=fingerprint:",
        "a=fingerprint:",
        Boundary::Anywhere,
    ),
    (
        "sdp marker a=ice-ufrag:",
        "a=ice-ufrag:",
        Boundary::Anywhere,
    ),
    ("sdp marker a=ice-pwd:", "a=ice-pwd:", Boundary::Anywhere),
    ("sdp marker m=audio", "m=audio ", Boundary::Anywhere),
    ("sdp marker v=0", "v=0", Boundary::SdpLine),
];

impl CanarySet {
    /// The PSK, everything derived from it and the invite that carries it.
    ///
    /// `suffix` tells two pairings apart in the names (`""` for the one under test).
    pub fn add_pairing(&mut self, suffix: &str, psk: &[u8]) {
        self.add(Canary::secret(&format!("psk{suffix}"), psk));
        let b64url = URL_SAFE_NO_PAD.encode(psk);
        self.add(Canary::text(&format!("psk_b64url{suffix}"), &b64url));
        let b64 = STANDARD.encode(psk);
        self.add(Canary::text(&format!("psk_b64{suffix}"), &b64));
        if let Some(seal) = derive_key(psk, Purpose::Seal) {
            self.add(Canary::secret(
                &format!("envelope_key{suffix}"),
                seal.as_bytes(),
            ));
        }
        if let Ok(adm) = URL_SAFE_NO_PAD.decode(derive_admission_key(psk).to_b64url()) {
            self.add(Canary::secret(&format!("admission_key{suffix}"), &adm));
        }
        // The room id is the base64url text of 16 derived bytes: the raw bytes cover the wire form
        // (alignment 0 of base64url) and every other encoding.
        if let Ok(room) = URL_SAFE_NO_PAD.decode(derive_room_id(psk)) {
            self.add(Canary::wire_value(&format!("room_id{suffix}"), &room));
        }
        // What the QR code and the invite link carry. The relay label is a placeholder: only the
        // key inside decides the verdict.
        let relay = InviteMailbox {
            kind: MailboxKind::Relay,
            url: "wss://relay-0.invalid".to_owned(),
        };
        if let Ok(invite) = build_invite(psk, &[relay], 1, true) {
            self.add(Canary::text(&format!("invite{suffix}"), &invite));
        }
    }

    /// The seed of one `Link` run (it predicts every nonce and secret the core draws).
    pub fn add_seed(&mut self, name: &str, seed: &[u8]) {
        self.add(Canary::secret(name, seed));
    }

    /// Plaintext SDP has no known value: its markers are searched instead. SDP legitimately
    /// travels as an offer or answer, so only log text is checked.
    pub fn add_sdp_markers(&mut self) {
        let needles = SDP_MARKERS
            .into_iter()
            .map(|(label, text, boundary)| Needle {
                label: label.to_owned(),
                bytes: text.as_bytes().to_vec(),
                boundary,
            })
            .collect();
        self.add(Canary {
            name: "plaintext_sdp".to_owned(),
            wire_ok: true,
            secret: None,
            needles,
        });
    }
}
