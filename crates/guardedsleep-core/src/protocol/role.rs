//! The two device roles of a pairing.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum Role {
    Baby,
    Parent,
}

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
