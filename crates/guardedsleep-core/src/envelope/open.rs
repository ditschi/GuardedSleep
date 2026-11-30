//! Opening: the checks run in a fixed order and nothing is recorded unless all of them pass.

use chacha20::rand_core::Rng;

use super::errors::OpenError;
use super::keys::SecretKey;
use super::opened::{Opened, Reply};
use super::parse::{Header, Parsed, parse_header, parse_plaintext};
use super::pin::pin_tag;
use super::seal::decrypt;
use super::session::SessionState;
use super::units::{Challenge, Seq, ct_eq};
use super::wire::{MessageClass, associated_data};
use super::{CHALLENGE_VALID_MS, PARENT_TAG_LEN};
use crate::time::MonoMs;

/// What the checks decided; applied only after all of them passed.
enum Verdict {
    /// From the confirmed session (or any non-`here` that passed).
    Accept,
    /// A `here` that echoes the open challenge of its (candidate) sender.
    Promote,
    /// A `here` from an unconfirmed session.
    Candidate,
}

/// What arrived: the class, the parsed plaintext and the clock reading of this call.
struct Incoming<'a> {
    class: MessageClass,
    parsed: &'a Parsed,
    now: MonoMs,
}

/// What applying a verdict changed for the caller.
struct Outcome {
    confirmed: bool,
    reply: Option<Reply>,
}

impl SessionState {
    /// Opens one envelope received on any mailbox. `now_ms` is the monotonic clock; `rng` draws
    /// the challenge of a reply.
    ///
    /// The checks run in this order: format, own role, tag, duplicate id, session rules. Nothing
    /// is recorded unless all of them pass. An `Err` must never cause any reply.
    pub fn open<R: Rng>(
        &mut self,
        key: &SecretKey,
        rng: &mut R,
        now_ms: u64,
        bytes: &[u8],
    ) -> Result<Opened, OpenError> {
        let now = MonoMs::new(now_ms);
        let header = parse_header(bytes)?;
        let head = header.head;
        if head.role == self.id.role {
            return Err(OpenError::OwnRole);
        }
        let plain = decrypt(key, &header).ok_or(OpenError::BadTag)?;
        if self.replay.contains(&head.nonce) {
            return Err(OpenError::Duplicate);
        }
        let parsed = parse_plaintext(&plain, head.class).ok_or(OpenError::Malformed)?;
        self.check_pin_tag(&header, &plain, &parsed)?;
        let incoming = Incoming {
            class: head.class,
            parsed: &parsed,
            now,
        };
        let verdict = self.check(&incoming)?;

        // Everything passed: now the state changes.
        self.replay.record(head.nonce, now);
        let outcome = self.apply(verdict, rng, &incoming);
        Ok(Opened {
            id: head.nonce.0,
            role: head.role,
            class: head.class,
            sender_session: parsed.sender,
            recipient_session: parsed.recipient,
            seq: parsed.seq.0,
            message: parsed.message,
            confirmed: outcome.confirmed,
            reply: outcome.reply,
        })
    }

    /// A baby that pinned a parent refuses every other parent here, before any session state is
    /// touched and before the message is looked at (early refusal, design section 4).
    fn check_pin_tag(
        &self,
        header: &Header<'_>,
        plain: &[u8],
        parsed: &Parsed,
    ) -> Result<(), OpenError> {
        let Some(key) = self.pins.required_peer_key() else {
            return Ok(());
        };
        let head = header.head;
        let ad = associated_data(head.role, head.class);
        let body = plain
            .get(..plain.len().saturating_sub(PARENT_TAG_LEN))
            .unwrap_or_default();
        let expected = pin_tag(key, &head.nonce.0, &ad, body);
        if ct_eq(&expected, &parsed.parent_tag) {
            Ok(())
        } else {
            Err(OpenError::NotPinned)
        }
    }

    fn check(&self, inc: &Incoming<'_>) -> Result<Verdict, OpenError> {
        if self.retired.contains(&inc.parsed.sender) {
            return Err(OpenError::RetiredSender);
        }
        if inc.class == MessageClass::Here {
            self.check_here(inc)
        } else {
            self.check_other(inc.parsed)
        }
    }

    /// Everything except `here` must come from the confirmed session, without challenge fields.
    fn check_other(&self, p: &Parsed) -> Result<Verdict, OpenError> {
        if p.challenge.is_set() || p.echo.is_set() {
            return Err(OpenError::Malformed);
        }
        if p.recipient != self.id.session {
            return Err(OpenError::WrongRecipient);
        }
        // A candidate or unknown session never gets past here: only a challenge confirms.
        if !self.is_current(p.sender) {
            return Err(OpenError::WrongSender);
        }
        self.check_seq(p.seq)
    }

    fn check_here(&self, inc: &Incoming<'_>) -> Result<Verdict, OpenError> {
        let p = inc.parsed;
        // A first `here` names nobody; every other `here` names our current session.
        if !p.recipient.is_none() && p.recipient != self.id.session {
            return Err(OpenError::WrongRecipient);
        }
        if self.is_current(p.sender) {
            return self.check_seq(p.seq);
        }
        if p.echo.is_set() {
            return self.check_echo(inc);
        }
        Ok(Verdict::Candidate)
    }

    /// A `here` of a candidate that echoes a challenge: it must be ours, open and still valid.
    fn check_echo(&self, inc: &Incoming<'_>) -> Result<Verdict, OpenError> {
        let p = inc.parsed;
        let open = self
            .candidates
            .find(p.sender)
            .and_then(|c| c.open.as_ref())
            .ok_or(OpenError::BadChallenge)?;
        if !open.value.matches(&p.echo) {
            return Err(OpenError::BadChallenge);
        }
        if inc.now.since(open.issued).as_millis() > CHALLENGE_VALID_MS {
            return Err(OpenError::ChallengeExpired);
        }
        Ok(Verdict::Promote)
    }

    fn check_seq(&self, seq: Seq) -> Result<Verdict, OpenError> {
        let fresh = self.peer.as_ref().is_some_and(|c| c.seqs.is_new(seq));
        if fresh {
            Ok(Verdict::Accept)
        } else {
            Err(OpenError::ReplayedSeq)
        }
    }

    fn apply<R: Rng>(&mut self, verdict: Verdict, rng: &mut R, inc: &Incoming<'_>) -> Outcome {
        match verdict {
            Verdict::Accept => Outcome {
                confirmed: false,
                reply: self.accept(inc),
            },
            Verdict::Promote => Outcome {
                confirmed: true,
                reply: self.confirm(inc),
            },
            Verdict::Candidate => Outcome {
                confirmed: false,
                reply: self.answer_candidate(rng, inc),
            },
        }
    }

    fn mark_peer_seq(&mut self, seq: Seq) {
        if let Some(peer) = self.peer.as_mut() {
            peer.seqs.mark(seq);
        }
    }

    /// An envelope of the confirmed session. A `here` with an open challenge means the peer is
    /// still waiting for our echo (the first one was lost): echo again, rarely and within the
    /// reply budget, so a lost echo costs seconds and not the challenge's life.
    fn accept(&mut self, inc: &Incoming<'_>) -> Option<Reply> {
        self.mark_peer_seq(inc.parsed.seq);
        if !(is_repeated_here(inc) && self.echo_is_allowed(inc.now)) {
            return None;
        }
        self.budget.spend_echo(inc.now);
        Some(echo_reply(inc.parsed))
    }

    fn echo_is_allowed(&self, now: MonoMs) -> bool {
        self.budget.echo_is_due(now) && self.budget.allows(now, false, self.peer.is_some())
    }

    /// A `here` that echoed our challenge: its sender is the confirmed session from now on.
    fn confirm(&mut self, inc: &Incoming<'_>) -> Option<Reply> {
        let p = inc.parsed;
        self.promote(p.sender);
        self.mark_peer_seq(p.seq);
        // The peer holds a challenge of its own for us: echo it so it can confirm us.
        if !(p.challenge.is_set() && self.budget.allows(inc.now, false, self.peer.is_some())) {
            return None;
        }
        self.budget.spend(inc.now, false);
        Some(echo_reply(p))
    }

    /// A `here` from an unconfirmed session: remember it and decide on the single answer. A new
    /// challenge goes out only when none is open; the open one is repeated to carry an echo of
    /// the peer's own challenge.
    fn answer_candidate<R: Rng>(&mut self, rng: &mut R, inc: &Incoming<'_>) -> Option<Reply> {
        let (p, now) = (inc.parsed, inc.now);
        let has_peer = self.peer.is_some();
        let candidate = self.candidates.entry(p.sender)?;
        let live = candidate.live_challenge(now);
        let issue = live.is_none();
        if !(issue || candidate.needs_echo(&p.challenge)) {
            return None;
        }
        if !self.budget.allows(now, issue, has_peer) {
            return None;
        }
        let value = live.unwrap_or_else(|| Challenge::fresh(rng));
        self.budget.spend(now, issue);
        candidate.record_answer(value, issue.then_some(now), p.challenge);
        Some(Reply {
            to: p.sender,
            challenge: value.0,
            echo: p.challenge.0,
        })
    }
}

/// A `here` that carries a challenge of its own.
fn is_repeated_here(inc: &Incoming<'_>) -> bool {
    inc.class == MessageClass::Here && inc.parsed.challenge.is_set()
}

/// The answer that only echoes the peer's challenge.
fn echo_reply(p: &Parsed) -> Reply {
    Reply {
        to: p.sender,
        challenge: Challenge::NONE.0,
        echo: p.challenge.0,
    }
}
