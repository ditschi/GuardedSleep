//! The two device roles of a pairing.

use serde_json::Value;

use super::Role;

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Baby => "baby",
            Role::Parent => "parent",
        }
    }

    pub(super) fn parse(v: &Value) -> Option<Role> {
        match v.as_str()? {
            "baby" => Some(Role::Baby),
            "parent" => Some(Role::Parent),
            _ => None,
        }
    }
}
