//! Seating a client in a room once it is authenticated (Required) or rate limited (Open).

use guardedsleep_core::protocol::{LEGACY_PROTOCOL_VERSION, PROTOCOL_VERSION, Role};
use serde_json::json;

use super::conns::Joined;
use super::effects::{CloseReason, RelayEffect, log, send};
use super::frame::JoinRequest;
use super::ids::{ClientId, ConnId, Millis};
use super::refusal::{INVALID_ROOM_ID, Refusal, TOO_MANY_ROOMS, VERSION_MISMATCH};
use super::rooms::{Member, Room};
use super::{Admission, Entropy, LogEvent, Relay};

/// Room ids of v3 rooms are 128-bit HKDF output, base64url without padding (ADR-004 amendment).
const V3_ROOM_ID_LEN: usize = 22;

/// First protocol version whose room ids are derived (see [`valid_v3_room_id`]).
const FIRST_DERIVED_ROOM_ID_VERSION: u64 = 3;

pub(super) fn valid_v3_room_id(room_id: &str) -> bool {
    room_id.len() == V3_ROOM_ID_LEN
        && room_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn is_supported_version(version: u64) -> bool {
    version == u64::from(PROTOCOL_VERSION) || version == u64::from(LEGACY_PROTOCOL_VERSION)
}

/// `room_id` is `None` on a Required relay: its rooms are named by a registration handle the
/// client never learns, and nothing stable may cross the LAN.
fn welcome_text(client_id: &ClientId, room_id: Option<&str>, stun_urls: &[String]) -> String {
    let mut welcome = json!({ "type": "welcome", "clientId": client_id.as_str() });
    if let (Some(room_id), Some(fields)) = (room_id, welcome.as_object_mut()) {
        fields.insert("roomId".to_owned(), json!(room_id));
    }
    if !stun_urls.is_empty()
        && let Some(fields) = welcome.as_object_mut()
    {
        fields.insert("iceServers".to_owned(), json!(stun_urls));
    }
    welcome.to_string()
}

impl<E: Entropy> Relay<E> {
    pub(super) fn join(
        &mut self,
        conn: ConnId,
        request: JoinRequest,
        now: Millis,
        out: &mut Vec<RelayEffect>,
    ) {
        match self.vet_join(conn, &request, now) {
            Ok(()) => self.seat(conn, request, now, out),
            Err(refusal) => self.refuse(conn, refusal, out),
        }
    }

    fn vet_join(
        &mut self,
        conn: ConnId,
        request: &JoinRequest,
        now: Millis,
    ) -> Result<(), Refusal> {
        check_protocol(request, self.cfg.admission)?;
        self.check_room_admits(conn, request, now)?;
        if let Some(room) = self.rooms.get(&request.room_id) {
            // A newer parent takes over from the old one on a Required relay (see `seat`).
            let takes_over =
                self.cfg.admission == Admission::Required && request.role == Role::Parent;
            if !takes_over {
                room.check_role_free(request.role, self.cfg.max_parents_per_room)?;
            }
        }
        Ok(())
    }

    /// An occupied room is pinned to its protocol version; a new room costs the client one token
    /// of its room budget.
    fn check_room_admits(
        &mut self,
        conn: ConnId,
        request: &JoinRequest,
        now: Millis,
    ) -> Result<(), Refusal> {
        let occupied = self
            .rooms
            .get(&request.room_id)
            .filter(|r| !r.members.is_empty());
        if let Some(room) = occupied {
            if room.protocol_version == request.version {
                return Ok(());
            }
            return Err(VERSION_MISMATCH.into());
        }
        let client = self.conns.get(conn).map(|c| c.client);
        if client.is_some_and(|client| self.limits.take_room(client, now)) {
            return Ok(());
        }
        Err(TOO_MANY_ROOMS.into())
    }

    fn is_complete(&self, room_id: &str) -> bool {
        self.rooms.get(room_id).is_some_and(Room::is_complete)
    }

    fn seat(
        &mut self,
        conn: ConnId,
        request: JoinRequest,
        now: Millis,
        out: &mut Vec<RelayEffect>,
    ) {
        let client_id = self.new_client_id();
        let room_id = request.room_id.as_str();
        if self.cfg.admission == Admission::Required && request.role == Role::Parent {
            self.make_room_for_parent(room_id, out);
        }
        let was_complete = self.is_complete(room_id);
        self.add_member(conn, &request, &client_id);
        if self.is_complete(room_id) {
            self.daily.record(room_id);
        }
        out.push(log(LogEvent::Joined(request.role)));
        let named_room = (self.cfg.admission == Admission::Open).then_some(room_id);
        let welcome = welcome_text(&client_id, named_room, &self.cfg.stun_urls);
        out.push(send(conn, welcome));
        // Credentials go out before the `members`/`peer` update that completes the room, so a
        // client has them before presence can start an attempt.
        for target in self.turn_targets(conn, room_id, was_complete) {
            self.issue_turn(target, now, out);
        }
        self.broadcast_members(room_id, out);
        self.announce_peers(conn, room_id, &client_id, out);
    }

    /// Closes the oldest parents of the room until one more fits. A phone that dropped off the
    /// Wi-Fi may leave its old socket half-open for a while; the parent that just proved the key
    /// must not be locked out by it.
    fn make_room_for_parent(&mut self, room_id: &str, out: &mut Vec<RelayEffect>) {
        let cap = self.cfg.max_parents_per_room.max(1);
        let parents: Vec<ConnId> = self.rooms.get(room_id).map_or_else(Vec::new, |room| {
            room.members
                .iter()
                .filter(|m| m.role == Role::Parent)
                .map(|m| m.conn)
                .collect()
        });
        let surplus = (parents.len() + 1).saturating_sub(cap);
        for old in parents.into_iter().take(surplus) {
            self.drop_conn(old, Some(CloseReason::Replaced), out);
        }
    }

    fn add_member(&mut self, conn: ConnId, request: &JoinRequest, client_id: &ClientId) {
        let room = self
            .rooms
            .entry(request.room_id.clone())
            .or_insert_with(|| Room::new(request.version));
        room.members.push(Member {
            conn,
            client_id: client_id.clone(),
            role: request.role,
        });
        if let Some(c) = self.conns.get_mut(conn) {
            c.joined = Some(Joined {
                room: request.room_id.clone(),
                client_id: client_id.clone(),
            });
        }
    }

    /// Who gets a credential when `conn` joined: a room that just became complete issues to
    /// everyone, a further parent joining a complete room only to itself.
    fn turn_targets(&self, conn: ConnId, room_id: &str, was_complete: bool) -> Vec<ConnId> {
        match self.rooms.get(room_id).filter(|r| r.is_complete()) {
            Some(_) if was_complete => vec![conn],
            Some(room) => room.members.iter().map(|m| m.conn).collect(),
            None => Vec::new(),
        }
    }

    /// The others learn the joiner's id; the joiner learns the first other member's id (or null).
    fn announce_peers(
        &self,
        conn: ConnId,
        room_id: &str,
        client_id: &ClientId,
        out: &mut Vec<RelayEffect>,
    ) {
        let Some(room) = self.rooms.get(room_id) else {
            return;
        };
        let announce = json!({ "type": "peer", "peerId": client_id.as_str() }).to_string();
        for m in room.members.iter().filter(|m| m.conn != conn) {
            out.push(send(m.conn, announce.clone()));
        }
        let first_other = room.first_other(conn).map(|m| m.client_id.as_str());
        out.push(send(
            conn,
            json!({ "type": "peer", "peerId": first_other }).to_string(),
        ));
    }
}

/// Protocol version and room id shape, before the relay looks at any room.
fn check_protocol(request: &JoinRequest, admission: Admission) -> Result<(), Refusal> {
    if !is_supported_version(request.version) {
        return Err(VERSION_MISMATCH.into());
    }
    // On a Required relay the "room id" is our own registration handle, not client input.
    let derived = request.version >= FIRST_DERIVED_ROOM_ID_VERSION && admission == Admission::Open;
    if derived && !valid_v3_room_id(&request.room_id) {
        return Err(INVALID_ROOM_ID.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_v3_room_id_is_22_url_safe_characters() {
        assert!(valid_v3_room_id("AAAAAAAAAAAAAAAAAAAAAA"));
        assert!(valid_v3_room_id("abc-_ABC123abc-_ABC123"));
        assert!(!valid_v3_room_id("short"));
        assert!(!valid_v3_room_id("AAAAAAAAAAAAAAAAAAAAA="));
    }
}
