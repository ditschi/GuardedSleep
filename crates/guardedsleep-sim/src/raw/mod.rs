//! Raw protocol clients ("strangers"): a third party in the room that speaks the signaling and
//! pairing protocol directly, without a `Link`, to mount the ADR-017 section 12 attacks. The
//! proof-level attackers (`WrongPsk`, `Reflect`) hold the room's PSK, as an attacker who got the
//! invite does, so their sealed envelopes authenticate and only the pairing proof and the DTLS
//! binding stop them. `ForgedOffer` is the outsider without the PSK and sends plaintext junk.
//!
//! `inbound` reads what the relay delivers, `offer` answers the baby's offers, `attacks` mounts the
//! forged traffic and the proof-level attacks.

use guardedsleep_core::pairing::decode_psk;
use guardedsleep_core::protocol::Role;
use guardedsleep_core::testing::SealedPeer;

use crate::scenario::Step;
use crate::world::{ActorIx, Time, World, synthetic_psk};

mod attacks;
mod inbound;
mod offer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawMode {
    /// Plays the parent, answers the baby's offer and sends a proof made with another PSK.
    WrongPsk,
    /// Plays the parent and echoes the baby's own proof back (reflection attack).
    Reflect,
    /// Sits in the room and sends forged offers, requests, candidates and stop notices.
    ForgedOffer,
    /// Holds the PSK and plays the baby (`role: baby`): announces itself with a `here`, answers the
    /// confirmation handshake and sends a stop notice sealed to the parent's session.
    PskStop,
}

impl RawMode {
    /// Whether this attacker plays the parent that requests and answers the baby's offers.
    fn answers_offers(self) -> bool {
        !matches!(self, RawMode::ForgedOffer | RawMode::PskStop)
    }

    /// The mode a `stranger_join` step names.
    fn from_name(name: Option<&str>) -> Option<RawMode> {
        match name {
            Some("wrong_psk") => Some(RawMode::WrongPsk),
            Some("reflect") => Some(RawMode::Reflect),
            Some("forged_offer") => Some(RawMode::ForgedOffer),
            Some("psk_stop") => Some(RawMode::PskStop),
            _ => None,
        }
    }
}

pub struct RawState {
    pub mode: RawMode,
    pub room: String,
    pub psk: Vec<u8>,
    pub spoof: bool,
    pub act_after_ms: u64,
    pub client_id: Option<String>,
    pub members: Vec<(String, Role)>,
    pub my_aid: Option<String>,
    pub last_request: Option<Time>,
    pub pc: Option<u32>,
    pub baby_fp: Option<String>,
    pub acted: bool,
    /// The PSK holder's sealed side (`WrongPsk`, `Reflect`); `None` for the PSK-less outsider.
    pub peer: Option<SealedPeer>,
    /// The room member the last `here` went to.
    pub greeted: Option<String>,
}

impl World {
    pub(crate) fn stranger_join(&mut self, st: &Step) {
        let Some(mode) = RawMode::from_name(st.mode.as_deref()) else {
            self.violations.push(format!(
                "stranger_join: unknown mode {:?}",
                st.mode.as_deref()
            ));
            return;
        };
        let role = st.role.unwrap_or(Role::Parent);
        let name = st.id.clone().unwrap_or_else(|| "stranger".into());
        // The PSK holders use the room's real PSK for envelopes; their proof key stays "B".
        let peer = (mode != RawMode::ForgedOffer)
            .then(|| {
                let room_psk = decode_psk(&self.actors[0].cfg.psk_b64url)?;
                Some(SealedPeer::new(role, &room_psk, 0x61))
            })
            .flatten();
        let raw = RawState {
            mode,
            room: self.target_room(),
            psk: synthetic_psk("B"),
            spoof: st.spoof_from.unwrap_or(false),
            act_after_ms: st.act_after_ms.unwrap_or(3_000),
            client_id: None,
            members: Vec::new(),
            my_aid: None,
            last_request: None,
            pc: None,
            baby_fp: None,
            acted: false,
            peer,
            greeted: None,
        };
        let a = ActorIx::from(self.add_raw_actor(&name, role, raw));
        self.open_signaling(a);
        self.schedule_raw_tick(a, 2_000);
    }

    pub(crate) fn raw_tick(&mut self, a: ActorIx) {
        if !self.actors[a].alive || self.actors[a].raw.is_none() {
            return;
        }
        if !self.actors[a].socks.is_empty() {
            self.raw_maybe_request(a);
            self.raw_psk_stop(a);
        }
        self.schedule_raw_tick(a, 2_000);
    }

    fn raw(&self, a: ActorIx) -> &RawState {
        self.actors[a].raw.as_ref().expect("raw")
    }

    fn raw_mut(&mut self, a: ActorIx) -> &mut RawState {
        self.actors[a].raw.as_mut().expect("raw")
    }

    fn raw_room(&self, a: ActorIx) -> String {
        self.actors[a].room.clone()
    }
}
