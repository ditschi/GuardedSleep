//! The connections the relay knows, with the per-client count that bounds them.

use std::collections::HashMap;

use super::ids::{ClientId, ClientKey, ConnId, Millis};

/// The room and identity a connection took by joining.
#[derive(Debug)]
pub(super) struct Joined {
    pub(super) room: String,
    pub(super) client_id: ClientId,
}

#[derive(Debug)]
pub(super) struct Conn {
    pub(super) client: ClientKey,
    /// Address group for the TURN credential cap (IPv4 address or IPv6 /64).
    pub(super) net: ClientKey,
    /// When the next TURN credential is due while the room stays complete.
    pub(super) renew_at: Option<Millis>,
    pub(super) connected_at: Millis,
    /// Pending admission nonce; consumed by the first `admit`.
    pub(super) nonce: Option<String>,
    pub(super) joined: Option<Joined>,
    pub(super) awaiting_pong: bool,
}

/// The address a connection came from, as opaque keys.
#[derive(Debug, Clone, Copy)]
pub(super) struct Origin {
    pub(super) client: ClientKey,
    pub(super) net: ClientKey,
}

impl Conn {
    pub(super) fn new(origin: Origin, nonce: Option<String>, connected_at: Millis) -> Self {
        Self {
            client: origin.client,
            net: origin.net,
            renew_at: None,
            connected_at,
            nonce,
            joined: None,
            awaiting_pong: false,
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct ConnTable {
    conns: HashMap<ConnId, Conn>,
    per_client: HashMap<ClientKey, usize>,
}

impl ConnTable {
    pub(super) fn len(&self) -> usize {
        self.conns.len()
    }

    pub(super) fn contains(&self, conn: ConnId) -> bool {
        self.conns.contains_key(&conn)
    }

    pub(super) fn get(&self, conn: ConnId) -> Option<&Conn> {
        self.conns.get(&conn)
    }

    pub(super) fn get_mut(&mut self, conn: ConnId) -> Option<&mut Conn> {
        self.conns.get_mut(&conn)
    }

    /// Whether `client` holds `cap` connections already; 0 disables the cap.
    pub(super) fn client_at_cap(&self, client: ClientKey, cap: usize) -> bool {
        cap > 0 && self.per_client.get(&client).copied().unwrap_or(0) >= cap
    }

    pub(super) fn insert(&mut self, conn: ConnId, entry: Conn) {
        *self.per_client.entry(entry.client).or_insert(0) += 1;
        self.conns.insert(conn, entry);
    }

    pub(super) fn remove(&mut self, conn: ConnId) -> Option<Conn> {
        let removed = self.conns.remove(&conn)?;
        if let Some(n) = self.per_client.get_mut(&removed.client) {
            *n = n.saturating_sub(1);
            if *n == 0 {
                self.per_client.remove(&removed.client);
            }
        }
        Some(removed)
    }

    /// Ids of the connections matching `pred`, in id order, so effects come out deterministically.
    pub(super) fn ids_where(&self, pred: impl Fn(&Conn) -> bool) -> Vec<ConnId> {
        let mut ids: Vec<ConnId> = self
            .conns
            .iter()
            .filter(|(_, c)| pred(c))
            .map(|(id, _)| *id)
            .collect();
        ids.sort();
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(client: u128) -> Conn {
        let key = ClientKey(client);
        Conn::new(
            Origin {
                client: key,
                net: key,
            },
            None,
            0,
        )
    }

    #[test]
    fn the_per_client_count_follows_inserts_and_removals() {
        let mut table = ConnTable::default();
        table.insert(ConnId(1), entry(9));
        table.insert(ConnId(2), entry(9));
        assert!(table.client_at_cap(ClientKey(9), 2));
        assert!(!table.client_at_cap(ClientKey(9), 3));
        assert!(!table.client_at_cap(ClientKey(9), 0));
        table.remove(ConnId(1));
        assert!(!table.client_at_cap(ClientKey(9), 2));
        assert!(table.remove(ConnId(1)).is_none());
        assert_eq!(table.len(), 1);
    }

    #[test]
    fn ids_come_out_sorted() {
        let mut table = ConnTable::default();
        for id in [5, 1, 3] {
            table.insert(ConnId(id), entry(u128::from(id)));
        }
        assert_eq!(
            table.ids_where(|_| true),
            vec![ConnId(1), ConnId(3), ConnId(5)]
        );
    }
}
