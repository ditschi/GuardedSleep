//! Shared fixtures: keys, seeded RNGs, a handshaken pair and a builder for hand-made envelopes.

use chacha20::ChaCha20Rng;
use chacha20::rand_core::SeedableRng;

use crate::envelope::{
    CHALLENGE_LEN, Frame, MessageClass, NO_CHALLENGE, NONCE_LEN, OpenError, Opened, Purpose,
    REPLY_BUDGET_WINDOW_MS, Reply, Sealed, SecretKey, SessionId, SessionState, derive_key,
    seal_with_nonce,
};
use crate::protocol::Role;

pub const PSK: [u8; 32] = [3; 32];

/// An envelope with chosen fields, as a peer holding the key (or a test) can build it. Defaults:
/// no recipient, sequence 0 and no challenge fields.
pub struct Forged {
    role: Role,
    class: MessageClass,
    recipient: SessionId,
    sender: SessionId,
    seq: u32,
    challenge: [u8; CHALLENGE_LEN],
    echo: [u8; CHALLENGE_LEN],
    nonce: u8,
}

impl Forged {
    pub fn new(role: Role, class: MessageClass, sender: SessionId, nonce: u8) -> Self {
        Self {
            role,
            class,
            recipient: SessionId::NONE,
            sender,
            seq: 0,
            challenge: NO_CHALLENGE,
            echo: NO_CHALLENGE,
            nonce,
        }
    }

    pub fn here(role: Role, sender: SessionId, nonce: u8) -> Self {
        Self::new(role, MessageClass::Here, sender, nonce)
    }

    pub fn to(mut self, recipient: SessionId) -> Self {
        self.recipient = recipient;
        self
    }

    pub fn seq(mut self, seq: u32) -> Self {
        self.seq = seq;
        self
    }

    pub fn challenge(mut self, challenge: [u8; CHALLENGE_LEN]) -> Self {
        self.challenge = challenge;
        self
    }

    pub fn echo(mut self, echo: [u8; CHALLENGE_LEN]) -> Self {
        self.echo = echo;
        self
    }

    pub fn seal(&self, k: &SecretKey) -> Sealed {
        let frame = Frame {
            role: self.role,
            class: self.class,
            recipient: self.recipient,
            sender: self.sender,
            seq: self.seq,
            challenge: self.challenge,
            echo: self.echo,
            tag_key: None,
        };
        seal_with_nonce(k, &frame, b"{\"m\":1}", [self.nonce; NONCE_LEN]).unwrap()
    }
}

pub fn key() -> SecretKey {
    derive_key(&PSK, Purpose::Seal).unwrap()
}

pub fn rng(n: u8) -> ChaCha20Rng {
    ChaCha20Rng::from_seed([n; 32])
}

pub fn sid(n: u8) -> SessionId {
    SessionId::new([n; 16])
}

/// A baby and a parent state with their RNGs, the key and a monotonic clock.
pub struct Pair {
    pub baby: SessionState,
    pub parent: SessionState,
    pub rb: ChaCha20Rng,
    pub rp: ChaCha20Rng,
    pub k: SecretKey,
    /// Monotonic clock of the next step.
    pub t: u64,
}

impl Pair {
    /// Two fresh states whose RNGs start from the given seeds; nothing is confirmed yet.
    pub fn new(baby_seed: u8, parent_seed: u8) -> Pair {
        let (mut rb, mut rp) = (rng(baby_seed), rng(parent_seed));
        let baby = SessionState::new(Role::Baby, SessionId::random(&mut rb));
        let parent = SessionState::new(Role::Parent, SessionId::random(&mut rp));
        Pair {
            baby,
            parent,
            rb,
            rp,
            k: key(),
            t: 0,
        }
    }

    /// Runs the whole challenge handshake from scratch.
    pub fn confirmed() -> Pair {
        let mut p = Pair::new(1, 2);
        p.handshake();
        p
    }

    /// A `here` of the baby to nobody (a first announcement).
    pub fn baby_announces(&mut self) -> Sealed {
        self.baby
            .seal(
                &self.k,
                &mut self.rb,
                MessageClass::Here,
                SessionId::NONE,
                b"here",
            )
            .unwrap()
    }

    /// A `here` of the parent to nobody (a first announcement).
    pub fn parent_announces(&mut self) -> Sealed {
        self.parent
            .seal(
                &self.k,
                &mut self.rp,
                MessageClass::Here,
                SessionId::NONE,
                b"here",
            )
            .unwrap()
    }

    /// The baby opens `s` at the clock reading `now` (no tick of its own).
    pub fn baby_opens_at(&mut self, now: u64, s: &Sealed) -> Result<Opened, OpenError> {
        self.baby.open(&self.k, &mut self.rb, now, &s.bytes)
    }

    /// The parent opens `s` at the clock reading `now` (no tick of its own).
    pub fn parent_opens_at(&mut self, now: u64, s: &Sealed) -> Result<Opened, OpenError> {
        self.parent.open(&self.k, &mut self.rp, now, &s.bytes)
    }

    /// The baby announces itself (its `Here` goes first); returns after both confirmed. Every
    /// step asserts what the design says happens.
    pub fn handshake(&mut self) {
        let h1 = self.baby_announces();
        // The first open runs at the current clock; the later ones tick first.
        let o1 = self.parent_opens_at(self.t, &h1).unwrap();
        assert!(!o1.confirmed);
        let r1 = o1.reply.expect("challenge for the candidate");
        assert_ne!(r1.challenge, NO_CHALLENGE);
        let s1 = self.parent_replies(&r1);
        let o2 = self.baby_opens(&s1).unwrap();
        // Naming our session is not enough: still a candidate.
        assert!(!o2.confirmed);
        assert_eq!(self.baby.peer_session(), None);
        let r2 = o2.reply.expect("challenge plus echo");
        assert_eq!(r2.echo, r1.challenge);
        let s2 = self.baby_replies(&r2);
        let o3 = self.parent_opens(&s2).unwrap();
        assert!(o3.confirmed);
        let r3 = o3.reply.expect("echo of the baby's challenge");
        assert_eq!(r3.challenge, NO_CHALLENGE);
        assert_eq!(r3.echo, r2.challenge);
        let s3 = self.parent_replies(&r3);
        let o4 = self.baby_opens(&s3).unwrap();
        assert!(o4.confirmed);
        assert!(o4.reply.is_none());
        assert_eq!(self.baby.peer_session(), Some(self.parent.own_session()));
        assert_eq!(self.parent.peer_session(), Some(self.baby.own_session()));
        self.t += 1;
    }

    pub fn parent_replies(&mut self, r: &Reply) -> Sealed {
        self.parent
            .seal_reply(&self.k, &mut self.rp, r, b"here")
            .unwrap()
    }

    pub fn baby_replies(&mut self, r: &Reply) -> Sealed {
        self.baby
            .seal_reply(&self.k, &mut self.rb, r, b"here")
            .unwrap()
    }

    /// The baby restarts: a new session, confirmed at the parent through the full exchange.
    /// Returns the previous baby session.
    pub fn restart_baby(&mut self) -> SessionId {
        let old = self.baby.own_session();
        self.rb = rng(self.rb.get_seed()[0].wrapping_add(7));
        self.baby = SessionState::new(Role::Baby, SessionId::random(&mut self.rb));
        // Replies are budgeted per 10 minutes while a session is confirmed.
        self.t += REPLY_BUDGET_WINDOW_MS;
        self.handshake();
        old
    }

    pub fn baby_sends(&mut self, class: MessageClass, msg: &[u8]) -> Sealed {
        self.baby
            .seal_to_peer(&self.k, &mut self.rb, class, msg)
            .unwrap()
    }

    pub fn parent_opens(&mut self, s: &Sealed) -> Result<Opened, OpenError> {
        self.t += 1;
        self.parent.open(&self.k, &mut self.rp, self.t, &s.bytes)
    }

    pub fn baby_opens(&mut self, s: &Sealed) -> Result<Opened, OpenError> {
        self.t += 1;
        self.baby.open(&self.k, &mut self.rb, self.t, &s.bytes)
    }

    /// An envelope of the confirmed baby session to the parent, with a chosen sequence number.
    pub fn baby_forges(&self, class: MessageClass, seq: u32, nonce: u8) -> Forged {
        Forged::new(Role::Baby, class, self.baby.own_session(), nonce)
            .to(self.parent.own_session())
            .seq(seq)
    }

    /// An introduction (`here` to nobody) from a parent session the baby never confirmed.
    pub fn parent_intro(&self, ghost: SessionId, nonce: u8) -> Sealed {
        Forged::here(Role::Parent, ghost, nonce).seal(&self.k)
    }

    /// The answer of a parent `ghost` to the baby: a `here` that echoes `challenge`.
    pub fn ghost_echo(
        &self,
        ghost: SessionId,
        challenge: [u8; CHALLENGE_LEN],
        nonce: u8,
    ) -> Sealed {
        Forged::here(Role::Parent, ghost, nonce)
            .to(self.baby.own_session())
            .seq(1)
            .echo(challenge)
            .seal(&self.k)
    }
}
