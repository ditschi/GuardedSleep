//! The admission keys of a relay that requires admission (ADR-021 section 1), memory only.

use guardedsleep_core::pairing::{AdmissionChallenge, AdmissionKey, verify_admission};

/// A relay holds as many keys as `max_admission_keys` allows and refuses one more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyTableFull;

/// Keys by registration handle. The handle is only a label for registering and removing a key and
/// for naming the pairing's room inside the relay; it is never sent to a client.
#[derive(Debug, Default)]
pub(super) struct AdmissionKeys {
    entries: Vec<(String, AdmissionKey)>,
}

impl AdmissionKeys {
    /// Adds or replaces the key of `handle`; replacing never counts against `max`.
    pub(super) fn set(
        &mut self,
        handle: &str,
        key: AdmissionKey,
        max: usize,
    ) -> Result<(), KeyTableFull> {
        if let Some(entry) = self.entries.iter_mut().find(|(h, _)| h == handle) {
            entry.1 = key;
            return Ok(());
        }
        if self.entries.len() >= max {
            return Err(KeyTableFull);
        }
        self.entries.push((handle.to_owned(), key));
        Ok(())
    }

    /// `None` when `handle` has no key, else whether it equals `key`.
    pub(super) fn matches(&self, handle: &str, key: &AdmissionKey) -> Option<bool> {
        let entry = self.entries.iter().find(|(h, _)| h == handle)?;
        Some(entry.1 == *key)
    }

    pub(super) fn remove(&mut self, handle: &str) {
        self.entries.retain(|(h, _)| h != handle);
    }

    /// The handle of the key that verifies `mac`. The joiner names no room, so every key is
    /// checked, each with the constant-time MAC comparison of the core. The loop has no early exit
    /// and no branch on a result: the hit is folded in by arithmetic, so neither the work nor the
    /// control flow reveals which key (if any) matched.
    pub(super) fn find(&self, challenge: &AdmissionChallenge<'_>, mac: &str) -> Option<&str> {
        let mut hit = 0usize;
        for (position, (_, key)) in self.entries.iter().enumerate() {
            let matched = usize::from(verify_admission(key, challenge, mac));
            hit = hit * (1 - matched) + (position + 1) * matched;
        }
        let (handle, _) = self.entries.get(hit.checked_sub(1)?)?;
        Some(handle)
    }
}

#[cfg(test)]
mod tests {
    use guardedsleep_core::pairing::{admission_mac, derive_admission_key};
    use guardedsleep_core::protocol::Role;

    use super::*;

    const NONCE: &str = "AAAAAAAAAAAAAAAAAAAAAA";

    fn key(n: u8) -> AdmissionKey {
        derive_admission_key(&[n; 32])
    }

    #[test]
    fn the_table_refuses_a_key_over_the_limit_but_replaces_in_place() {
        let mut keys = AdmissionKeys::default();
        assert_eq!(keys.set("a", key(1), 2), Ok(()));
        assert_eq!(keys.set("b", key(2), 2), Ok(()));
        assert_eq!(keys.set("c", key(3), 2), Err(KeyTableFull));
        assert_eq!(keys.set("a", key(9), 2), Ok(()));
        assert_eq!(keys.matches("a", &key(9)), Some(true));
        keys.remove("b");
        assert_eq!(keys.matches("b", &key(2)), None);
        assert_eq!(keys.set("c", key(3), 2), Ok(()));
    }

    #[test]
    fn find_returns_the_handle_of_the_matching_key_at_any_position() {
        let mut keys = AdmissionKeys::default();
        for (n, handle) in (1u8..).zip(["a", "b", "c", "d"]) {
            keys.set(handle, key(n), 4).unwrap();
        }
        let challenge = AdmissionChallenge {
            nonce: NONCE,
            role: Role::Parent,
        };
        for (n, handle) in (1u8..).zip(["a", "b", "c", "d"]) {
            let mac = admission_mac(&key(n), &challenge).unwrap();
            assert_eq!(keys.find(&challenge, &mac), Some(handle));
        }
        let stranger = admission_mac(&key(7), &challenge).unwrap();
        assert_eq!(keys.find(&challenge, &stranger), None);
        assert_eq!(AdmissionKeys::default().find(&challenge, &stranger), None);
    }
}
