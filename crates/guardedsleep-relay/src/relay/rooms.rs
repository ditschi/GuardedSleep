//! Rooms and their members: who sits in a room, which roles are taken, who receives a signal.

use guardedsleep_core::protocol::Role;

use super::ids::{ClientId, ConnId};
use super::refusal::{
    BABY_TAKEN, PARENT_CAP, ProtocolError, Rejection, SIGNAL_TARGET_REQUIRED, UNKNOWN_SIGNAL_TARGET,
};

/// Rooms with at most this many members need no explicit signal target.
const MAX_MEMBERS_WITHOUT_TARGET: usize = 2;

#[derive(Debug)]
pub(super) struct Member {
    pub(super) conn: ConnId,
    pub(super) client_id: ClientId,
    pub(super) role: Role,
}

#[derive(Debug)]
pub(super) struct Room {
    /// Protocol version of the first member; the room is pinned to it while it is non-empty.
    pub(super) protocol_version: u64,
    /// In join order.
    pub(super) members: Vec<Member>,
}

impl Room {
    pub(super) fn new(protocol_version: u64) -> Self {
        Self {
            protocol_version,
            members: Vec::new(),
        }
    }

    fn has_role(&self, role: Role) -> bool {
        self.members.iter().any(|m| m.role == role)
    }

    fn count_role(&self, role: Role) -> usize {
        self.members.iter().filter(|m| m.role == role).count()
    }

    /// A room that may hold TURN credentials: v3 (derived room ids), one baby and one parent.
    pub(super) fn is_complete(&self) -> bool {
        self.protocol_version >= 3 && self.has_role(Role::Baby) && self.has_role(Role::Parent)
    }

    /// Whether another member may take `role`: one baby, at most `max_parents` parents.
    pub(super) fn check_role_free(&self, role: Role, max_parents: usize) -> Result<(), Rejection> {
        match role {
            Role::Baby if self.has_role(Role::Baby) => Err(BABY_TAKEN),
            Role::Parent if self.count_role(Role::Parent) >= max_parents => Err(PARENT_CAP),
            _ => Ok(()),
        }
    }

    /// The member another member's signal goes to: the named one, or the only other one in a room
    /// of at most two. `Ok(None)` when nobody else is there.
    pub(super) fn signal_target(
        &self,
        own_id: &ClientId,
        to: Option<&ClientId>,
    ) -> Result<Option<&Member>, ProtocolError> {
        match to {
            Some(id) => self
                .members
                .iter()
                .find(|m| m.client_id == *id && m.client_id != *own_id)
                .map(Some)
                .ok_or(UNKNOWN_SIGNAL_TARGET),
            None if self.members.len() <= MAX_MEMBERS_WITHOUT_TARGET => {
                Ok(self.members.iter().find(|m| m.client_id != *own_id))
            }
            None => Err(SIGNAL_TARGET_REQUIRED),
        }
    }

    /// The first member that is not `conn`.
    pub(super) fn first_other(&self, conn: ConnId) -> Option<&Member> {
        self.members.iter().find(|m| m.conn != conn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The id of the member of connection `n`.
    fn id(conn: ConnId) -> ClientId {
        ClientId::named(format!("m{}", conn.0))
    }

    /// A v3 room whose members take connections 1, 2, ... with the given roles.
    fn room_with(roles: &[Role]) -> Room {
        let mut room = Room::new(3);
        for (n, role) in (1..).zip(roles) {
            let conn = ConnId(n);
            room.members.push(Member {
                conn,
                client_id: id(conn),
                role: *role,
            });
        }
        room
    }

    #[test]
    fn a_room_is_complete_with_both_roles_on_a_derived_room_id() {
        let mut room = room_with(&[Role::Baby]);
        assert!(!room.is_complete());
        room = room_with(&[Role::Baby, Role::Parent]);
        assert!(room.is_complete());
        room.protocol_version = 2;
        assert!(!room.is_complete());
    }

    #[test]
    fn a_second_baby_and_a_parent_over_the_cap_are_refused() {
        let room = room_with(&[Role::Baby, Role::Parent]);
        let baby = room.check_role_free(Role::Baby, 1).unwrap_err();
        assert_eq!(baby.reason, BABY_TAKEN.reason);
        let parent = room.check_role_free(Role::Parent, 1).unwrap_err();
        assert_eq!(parent.reason, PARENT_CAP.reason);
        assert!(room.check_role_free(Role::Parent, 2).is_ok());
    }

    #[test]
    fn a_signal_without_target_goes_to_the_only_other_member() {
        let pair = room_with(&[Role::Baby, Role::Parent]);
        let other = pair.signal_target(&id(ConnId(1)), None).unwrap().unwrap();
        assert_eq!(other.client_id, id(ConnId(2)));
        let alone = room_with(&[Role::Baby]);
        assert!(alone.signal_target(&id(ConnId(1)), None).unwrap().is_none());
    }

    #[test]
    fn a_signal_in_a_room_of_three_needs_a_known_target() {
        let crowd = room_with(&[Role::Baby, Role::Parent, Role::Parent]);
        let missing = crowd.signal_target(&id(ConnId(1)), None).unwrap_err();
        assert_eq!(missing.code, SIGNAL_TARGET_REQUIRED.code);
        let named = crowd
            .signal_target(&id(ConnId(1)), Some(&id(ConnId(3))))
            .unwrap()
            .unwrap();
        assert_eq!(named.conn, ConnId(3));
        let itself = crowd
            .signal_target(&id(ConnId(1)), Some(&id(ConnId(1))))
            .unwrap_err();
        assert_eq!(itself.message, UNKNOWN_SIGNAL_TARGET.message);
    }
}
