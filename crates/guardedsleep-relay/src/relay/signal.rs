//! Forwarding a signal to the other member of the sender's room.

use serde_json::{Value, json};

use super::effects::{RelayEffect, send};
use super::ids::{ClientId, ConnId};
use super::refusal::{NOT_JOINED, ProtocolError, ROOM_MISMATCH};
use super::{Admission, Entropy, Relay};

/// A `signal` message as the client sent it.
#[derive(Debug)]
pub(super) struct SignalRequest {
    /// `None` when the client sent none; only an Open relay needs one.
    pub(super) room_id: Option<String>,
    pub(super) to: Option<ClientId>,
    pub(super) payload: Value,
}

/// Where a signal goes and who it is from.
struct Delivery {
    target: ConnId,
    from: ClientId,
}

impl<E: Entropy> Relay<E> {
    /// The payload is opaque to the relay. Since the alpha connection model it is a sealed
    /// envelope, `{"env": "<base64url>"}` (`signaling-mailboxes`); the relay forwards whatever
    /// JSON it got and never reads, resizes or logs it.
    pub(super) fn on_signal(
        &mut self,
        conn: ConnId,
        request: SignalRequest,
        out: &mut Vec<RelayEffect>,
    ) {
        match self.route_signal(conn, &request) {
            Ok(Some(delivery)) => {
                let text = json!({ "type": "signal", "from": delivery.from.as_str(), "payload": request.payload });
                out.push(send(delivery.target, text.to_string()));
            }
            Ok(None) => {}
            Err(error) => out.push(error.reply(conn)),
        }
    }

    fn route_signal(
        &self,
        conn: ConnId,
        request: &SignalRequest,
    ) -> Result<Option<Delivery>, ProtocolError> {
        let joined = self
            .conns
            .get(conn)
            .and_then(|c| c.joined.as_ref())
            .ok_or(NOT_JOINED)?;
        // A Required relay seats by key and no client knows a room id, so none is checked there.
        let names_the_room = request.room_id.as_deref() == Some(joined.room.as_str());
        if self.cfg.admission == Admission::Open && !names_the_room {
            return Err(ROOM_MISMATCH);
        }
        let Some(room) = self.rooms.get(&joined.room) else {
            return Ok(None);
        };
        let target = room.signal_target(&joined.client_id, request.to.as_ref())?;
        Ok(target.map(|m| Delivery {
            target: m.conn,
            from: joined.client_id.clone(),
        }))
    }
}
