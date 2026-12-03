//! Answering the baby's offers like a parent would, to mount the proof-level attacks.

use guardedsleep_core::pairing::extract_sha256_fingerprint;
use guardedsleep_core::protocol::SignalPayload;

use crate::world::{ActorIx, World};

impl World {
    /// Asks the baby for an offer, at most every five seconds and never while a connection of this
    /// client is alive.
    pub(super) fn raw_maybe_request(&mut self, a: ActorIx) {
        let raw = self.raw(a);
        if !raw.mode.answers_offers() {
            return;
        }
        let active = raw
            .pc
            .and_then(|h| self.actors[a].pcs.get(&h))
            .is_some_and(|p| !p.closed && !p.failed);
        let due = raw
            .last_request
            .is_none_or(|t| self.now.saturating_sub(t) >= 5_000);
        let Some(baby) = self.raw_baby(a) else {
            return;
        };
        if active || !due {
            return;
        }
        let aid = self.rng.aid();
        let now = self.now;
        let raw = self.raw_mut(a);
        raw.my_aid = Some(aid.clone());
        raw.last_request = Some(now);
        self.raw_send_signal(a, &baby, &SignalPayload::RequestOffer { aid });
    }

    /// A signal from the baby: an offer is answered with a connection of its own and a proof.
    pub(super) fn raw_on_signal(&mut self, a: ActorIx, from: &str, payload: SignalPayload) {
        let SignalPayload::Sdp {
            aid: offer_aid,
            sdp_type,
            sdp,
            re,
        } = payload
        else {
            return;
        };
        if !self.raw(a).mode.answers_offers() {
            return;
        }
        if sdp_type != "offer" || self.raw_baby(a).as_deref() != Some(from) {
            return;
        }
        if let Some(old) = self.raw(a).pc {
            self.pc_close(a.index(), old);
        }
        let handle = self.actors[a].next_raw_handle;
        self.actors[a].next_raw_handle += 1;
        self.new_pc(a, handle);
        self.set_remote(a, handle, &sdp);
        let own = self.raw(a).my_aid.clone();
        let answer_aid = if re.is_some() && re == own {
            own.unwrap_or_default()
        } else {
            self.rng.aid()
        };
        let fp = self.actors[a].pcs[&handle].fp.clone();
        let answer_sdp = self.sdp_for(a, &fp);
        let raw = self.raw_mut(a);
        raw.pc = Some(handle);
        raw.baby_fp = extract_sha256_fingerprint(&sdp);
        self.actors[a].pcs.get_mut(&handle).expect("pc").local = true;
        self.raw_send_signal(
            a,
            from,
            &SignalPayload::Sdp {
                aid: answer_aid,
                sdp_type: "answer".into(),
                sdp: answer_sdp,
                // The answer names the offer it answers (D9).
                re: Some(offer_aid),
            },
        );
        self.maybe_connect(a, handle);
    }
}
