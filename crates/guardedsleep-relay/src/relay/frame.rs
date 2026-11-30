//! Inbound frames: budget, size, parse, then one handler per message type.

use guardedsleep_core::pairing::{AdmissionChallenge, verify_admission};
use guardedsleep_core::protocol::{ClientMessage, Role, parse_client_message};
use serde_json::json;

use super::effects::{CloseReason, RelayEffect, send};
use super::ids::{ClientId, ConnId, Millis};
use super::refusal::{
    ADMISSION_FAILED, ADMISSION_REQUIRED, ALREADY_JOINED, BAD_JSON, Refusal, TOO_MANY_ATTEMPTS,
    TOO_MANY_MESSAGES, UNEXPECTED_MESSAGE,
};
use super::signal::SignalRequest;
use super::{Admission, Entropy, Relay};

/// What a client asks for when it wants to join a room.
#[derive(Debug)]
pub(super) struct JoinRequest {
    pub(super) role: Role,
    pub(super) room_id: String,
    pub(super) version: u64,
}

/// A join request together with the client's answer to the admission nonce.
#[derive(Debug)]
struct AdmitRequest {
    join: JoinRequest,
    mac: String,
}

impl<E: Entropy> Relay<E> {
    pub fn on_frame(&mut self, conn: ConnId, bytes: &[u8], now: Millis) -> Vec<RelayEffect> {
        let mut out = Vec::new();
        if let Some(msg) = self.accept_frame(conn, bytes, now, &mut out) {
            self.dispatch(conn, msg, now, &mut out);
        }
        out
    }

    /// The parsed message when the frame is within budget and size and valid; otherwise the
    /// matching answer is in `out`.
    fn accept_frame(
        &mut self,
        conn: ConnId,
        bytes: &[u8],
        now: Millis,
        out: &mut Vec<RelayEffect>,
    ) -> Option<ClientMessage> {
        let c = self.conns.get_mut(conn)?;
        c.awaiting_pong = false;
        let joined = c.joined.is_some();
        if !self.limits.take_frame(conn, joined, now) {
            self.refuse(conn, TOO_MANY_MESSAGES.into(), out);
            return None;
        }
        if bytes.len() > self.cfg.max_frame_bytes {
            self.drop_conn(conn, Some(CloseReason::TooLarge), out);
            return None;
        }
        let msg = std::str::from_utf8(bytes)
            .ok()
            .and_then(parse_client_message);
        if msg.is_none() {
            out.push(BAD_JSON.reply(conn));
        }
        msg
    }

    fn dispatch(
        &mut self,
        conn: ConnId,
        msg: ClientMessage,
        now: Millis,
        out: &mut Vec<RelayEffect>,
    ) {
        match msg {
            ClientMessage::Ping => out.push(send(conn, json!({ "type": "pong" }).to_string())),
            ClientMessage::Hello {
                role,
                room_id,
                protocol_version,
            } => {
                let join = JoinRequest {
                    role,
                    room_id,
                    version: protocol_version,
                };
                self.on_hello(conn, join, now, out);
            }
            ClientMessage::Admit {
                role,
                room_id,
                protocol_version,
                mac,
            } => {
                let join = JoinRequest {
                    role,
                    room_id,
                    version: protocol_version,
                };
                self.on_admit(conn, AdmitRequest { join, mac }, now, out);
            }
            ClientMessage::Signal {
                room_id,
                to,
                payload,
            } => {
                let request = SignalRequest {
                    room_id,
                    to: to.map(ClientId::named),
                    payload,
                };
                self.on_signal(conn, request, out);
            }
        }
    }

    fn on_hello(
        &mut self,
        conn: ConnId,
        join: JoinRequest,
        now: Millis,
        out: &mut Vec<RelayEffect>,
    ) {
        match self.vet_hello(conn, now) {
            Ok(()) => self.join(conn, join, now, out),
            Err(refusal) => self.refuse(conn, refusal, out),
        }
    }

    fn vet_hello(&mut self, conn: ConnId, now: Millis) -> Result<(), Refusal> {
        self.ensure_not_joined(conn)?;
        if self.cfg.admission == Admission::Required {
            return Err(ADMISSION_REQUIRED.into());
        }
        self.charge_hello(conn, now)
    }

    fn on_admit(
        &mut self,
        conn: ConnId,
        request: AdmitRequest,
        now: Millis,
        out: &mut Vec<RelayEffect>,
    ) {
        match self.vet_admit(conn, &request, now) {
            Ok(()) => {
                out.push(super::effects::log(super::LogEvent::Admitted));
                self.join(conn, request.join, now, out);
            }
            Err(refusal) => self.refuse(conn, refusal, out),
        }
    }

    fn vet_admit(
        &mut self,
        conn: ConnId,
        request: &AdmitRequest,
        now: Millis,
    ) -> Result<(), Refusal> {
        if self.cfg.admission != Admission::Required {
            return Err(UNEXPECTED_MESSAGE.into());
        }
        self.ensure_not_joined(conn)?;
        self.charge_hello(conn, now)?;
        self.verify_answer(conn, request)
    }

    fn ensure_not_joined(&self, conn: ConnId) -> Result<(), Refusal> {
        if self.is_joined(conn) {
            return Err(ALREADY_JOINED.into());
        }
        Ok(())
    }

    /// Counts one join attempt of the connection's client against its budget.
    fn charge_hello(&mut self, conn: ConnId, now: Millis) -> Result<(), Refusal> {
        let client = self.conns.get(conn).map(|c| c.client);
        if client.is_some_and(|client| self.limits.take_hello(client, now)) {
            return Ok(());
        }
        Err(TOO_MANY_ATTEMPTS.into())
    }

    /// One attempt per connection: the nonce is spent whether or not the answer verifies.
    fn verify_answer(&mut self, conn: ConnId, request: &AdmitRequest) -> Result<(), Refusal> {
        let join = &request.join;
        let nonce = self.conns.get_mut(conn).and_then(|c| c.nonce.take());
        match (nonce, self.keys.get(&join.room_id)) {
            (Some(nonce), Some(key))
                if verify_admission(
                    key,
                    &AdmissionChallenge {
                        nonce: &nonce,
                        role: join.role,
                        room_id: &join.room_id,
                    },
                    &request.mac,
                ) =>
            {
                Ok(())
            }
            _ => Err(ADMISSION_FAILED.into()),
        }
    }
}
