//! Typed access to the fields of one conformance case.

use serde_json::Value;

use crate::pairing::decode_psk;
use crate::protocol::Role;

use super::hex::from_hex;

/// One conformance case: a JSON object whose fields are read with the errors the vectors expect.
pub(super) struct Case<'a>(pub(super) &'a Value);

impl<'a> Case<'a> {
    pub(super) fn str(&self, key: &str) -> Result<&'a str, String> {
        self.0
            .get(key)
            .and_then(Value::as_str)
            .ok_or(format!("missing {key}"))
    }

    pub(super) fn uint(&self, key: &str) -> Result<u64, String> {
        self.0
            .get(key)
            .and_then(Value::as_u64)
            .ok_or(format!("missing {key}"))
    }

    pub(super) fn role(&self, key: &str) -> Result<Role, String> {
        match self.str(key)? {
            "baby" => Ok(Role::Baby),
            "parent" => Ok(Role::Parent),
            other => Err(format!("bad {key} {other}")),
        }
    }

    /// The `psk_b64url` field, decoded.
    pub(super) fn psk(&self) -> Result<Vec<u8>, String> {
        decode_psk(self.str("psk_b64url")?).ok_or("bad psk".to_owned())
    }

    /// The hex `secret` field, decoded.
    pub(super) fn secret(&self) -> Result<Vec<u8>, String> {
        from_hex(self.str("secret")?).ok_or("bad secret".to_owned())
    }

    /// The development-only loopback switch of the invite codec; absent means off.
    pub(super) fn dev_loopback(&self) -> bool {
        self.0
            .get("allow_dev_loopback")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
}

pub(super) fn to_value<T: serde::Serialize>(v: T) -> Result<Value, String> {
    serde_json::to_value(v).map_err(|e| e.to_string())
}
